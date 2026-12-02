-- Sizes every table from its content, so `just arena` is idempotent and grid
-- tables fit `--columns`.
--
-- Pandoc reads a grid table's column widths back from its dashes and rounds
-- them, so without this a table shrinks by a column on each run. Here each
-- column gets its natural width when the table fits, else its longest
-- unbreakable token plus a share of the rest. Pandoc draws a column of
-- relative width `w` as `floor(w * columns) - 1` dashes, padding included.

local columns = PANDOC_WRITER_OPTIONS.columns

-- The cell as Markdown on one line per block, as the writer would print it.
local function render(cell)
  return pandoc.write(
    pandoc.Pandoc(cell.contents),
    "markdown-smart-fancy_lists",
    { columns = 100000 }
  )
end

-- `line` with the spaces inside code spans replaced, so a span counts as one
-- word. A span opens with a run of backticks and closes with a run of the
-- same length (`` `a` b ``).
local function mask_code(line)
  local out, at = {}, 1
  while true do
    local open, close = line:find("`+", at)
    if not open then break end
    local fence = line:sub(open, close)
    local stop = close + 1
    local finish
    while true do
      local s, e = line:find("`+", stop)
      if not s then break end
      if e - s + 1 == #fence then finish = e break end
      stop = e + 1
    end
    if not finish then break end
    out[#out + 1] = line:sub(at, open - 1)
    out[#out + 1] = (line:sub(open, finish):gsub(" ", "\0"))
    at = finish + 1
  end
  out[#out + 1] = line:sub(at)
  return table.concat(out)
end

-- The widest line and the widest token the writer cannot break: a word, or a
-- code span with its spaces.
local function measure(cell)
  local text = render(cell)
  local natural, token = 0, 0
  for line in text:gmatch("[^\n]+") do
    natural = math.max(natural, utf8.len(line) or #line)
    for word in mask_code(line):gmatch("%S+") do
      token = math.max(token, utf8.len(word) or #word)
    end
  end
  return natural, token
end

local function cells(t)
  local rows = {}
  for _, row in ipairs(t.head.rows) do rows[#rows + 1] = row end
  for _, body in ipairs(t.bodies) do
    for _, row in ipairs(body.body) do rows[#rows + 1] = row end
  end
  for _, row in ipairs(t.foot.rows) do rows[#rows + 1] = row end
  return rows
end

-- Sets `t`'s column widths so it fits `limit` characters, the columns left
-- after the indentation of the lists and quotes it sits in.
local function size(t, limit)
  local count = #t.colspecs
  local natural, token = {}, {}
  for i = 1, count do natural[i], token[i] = 0, 0 end
  for _, row in ipairs(cells(t)) do
    for i, cell in ipairs(row.cells) do
      if i <= count then
        local n, k = measure(cell)
        natural[i] = math.max(natural[i], n)
        token[i] = math.max(token[i], k)
      end
    end
  end

  -- Content characters left once borders and padding are paid.
  local room = limit - (count + 1) - 2 * count
  local width, wanted, slack = {}, 0, 0
  for i = 1, count do
    wanted = wanted + natural[i]
    slack = slack + natural[i] - token[i]
  end
  if wanted <= room then
    for i = 1, count do width[i] = natural[i] end
  else
    local spare = room
    for i = 1, count do spare = spare - token[i] end
    for i = 1, count do
      local share = 0
      if spare > 0 and slack > 0 then
        share = math.floor(spare * (natural[i] - token[i]) / slack)
      end
      width[i] = token[i] + share
    end
  end

  for i = 1, count do
    -- `width + 2` dashes, so `floor(w * columns) = width + 3`; the half
    -- keeps the floor off a rounding edge. Pandoc scales by `columns`
    -- whatever the indentation.
    t.colspecs[i] = { t.colspecs[i][1], (width[i] + 3.5) / columns }
  end
  return t
end

-- How far the writer indents an ordered list's items: its widest marker
-- (`10.`) and a space, at least 4 (`1.  `).
local function ordered_indent(list)
  local last = list.start + #list.content - 1
  return math.max(4, #tostring(last) + 2)
end

local fit

local function fit_items(items, indent)
  for i, item in ipairs(items) do items[i] = fit(item, indent) end
  return items
end

-- Sizes every table in `blocks`, which the writer indents by `indent`.
fit = function(blocks, indent)
  for i, block in ipairs(blocks) do
    if block.t == "Table" then
      blocks[i] = size(block, columns - indent)
    elseif block.t == "BulletList" then
      block.content = fit_items(block.content, indent + 2)
    elseif block.t == "OrderedList" then
      block.content = fit_items(block.content, indent + ordered_indent(block))
    elseif block.t == "BlockQuote" then
      block.content = fit(block.content, indent + 2)
    elseif block.t == "Div" then
      block.content = fit(block.content, indent)
    elseif block.t == "DefinitionList" then
      local entries = block.content
      for _, entry in ipairs(entries) do
        entry[2] = fit_items(entry[2], indent + 4)
      end
      block.content = entries
    end
    blocks[i] = block
  end
  return blocks
end

function Pandoc(doc)
  doc.blocks = fit(doc.blocks, 0)
  return doc
end
