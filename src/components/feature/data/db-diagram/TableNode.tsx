import type { NodeProps } from '@xyflow/react'
import { Handle, Position } from '@xyflow/react'
import { memo, useCallback, useRef, useState } from 'react'

import { Button, SelectInput, TextInput } from '@/components/common'
import { XIcon } from '@/components/common/icon'
import { COLUMN_TYPES } from '@/diagram/defaults'
import { columnHandleId } from '@/diagram/projections'
import type { ColumnType, TableColumn, TableNode } from '@/types'
import { cnMerge } from '@/utils'

import { useDiagramEditor } from './DiagramContext'

const NEW_COLUMN: Omit<TableColumn, 'id'> = {
  name: 'column',
  type: 'TEXT',
  constraints: { isPrimaryKey: false, isForeignKey: false, isNullable: true, isUnique: false },
}

const COLUMN_TYPE_OPTIONS = COLUMN_TYPES.map((t) => ({ label: t, value: t }))

const CONSTRAINT_COLORS: Record<string, string> = {
  error:
    'data-[state=active]:bg-error/15 data-[state=active]:text-error data-[state=active]:ring-1 data-[state=active]:ring-error/30',
  info: 'data-[state=active]:bg-info/15 data-[state=active]:text-info data-[state=active]:ring-1 data-[state=active]:ring-info/30',
  success:
    'data-[state=active]:bg-success/15 data-[state=active]:text-success data-[state=active]:ring-1 data-[state=active]:ring-success/30',
  warning:
    'data-[state=active]:bg-warning/15 data-[state=active]:text-warning data-[state=active]:ring-1 data-[state=active]:ring-warning/30',
}

const ConstraintToggle = ({
  active,
  color,
  label,
  name,
  onClick,
}: {
  active: boolean
  color: keyof typeof CONSTRAINT_COLORS
  label: string
  name: string
  onClick: () => void
}) => {
  return (
    <button
      className={cnMerge(
        'rounded px-1 py-0.5 text-[10px] leading-none font-bold transition-colors',
        CONSTRAINT_COLORS[color] ?? '',
      )}
      aria-label={name}
      aria-pressed={active}
      data-state={active ? 'active' : 'inactive'}
      onClick={(e) => {
        e.stopPropagation()
        onClick()
      }}
      title={name}
      type="button"
    >
      {label}
    </button>
  )
}

// Memoized: node data is plain (no callbacks) and kept referentially stable by
// createFlowProjector, so a node re-renders only when its own table changes.
const TableNodeImpl = ({ data, id }: NodeProps<TableNode>) => {
  const editor = useDiagramEditor()
  const [editing, setEditing] = useState(false)
  const [editName, setEditName] = useState(data.tableName)
  const inputRef = useRef<HTMLInputElement>(null)

  const startEditing = useCallback(() => {
    setEditName(data.tableName)
    setEditing(true)
    requestAnimationFrame(() => inputRef.current?.focus())
  }, [data.tableName])

  const commitName = useCallback(() => {
    const trimmed = editName.trim()
    if (trimmed && trimmed !== data.tableName) {
      editor.renameTable(id, trimmed)
    } else {
      setEditName(data.tableName)
    }
    setEditing(false)
  }, [data.tableName, editName, editor, id])

  const handleConstraintChange = (
    column: TableColumn,
    field: 'isForeignKey' | 'isNullable' | 'isPrimaryKey' | 'isUnique',
  ) => {
    editor.updateColumn(id, column.id, {
      constraints: { ...column.constraints, [field]: !column.constraints[field] },
    })
  }

  return (
    <div
      className="min-w-[220px] rounded-lg border border-gray-800 bg-gray-950 shadow-lg"
      data-testid={`table-node-${id}`}
    >
      {/* Header */}
      <div className="flex items-center justify-between rounded-t-lg border-b border-gray-800 bg-gray-900 px-3 py-2">
        {editing ? (
          <TextInput
            block={false}
            aria-label="Table name"
            name="table-name"
            onBlur={commitName}
            onChange={(value) => setEditName(value)}
            onEnter={commitName}
            onEscape={() => {
              setEditName(data.tableName)
              setEditing(false)
            }}
            ref={inputRef}
            size="compact"
            type="text"
            value={editName}
          />
        ) : (
          <Button onClick={startEditing} size="small" variant="text">
            <span className="font-bold">🗄️ {data.tableName}</span>
          </Button>
        )}
        <button
          aria-label={`Delete table ${data.tableName}`}
          className="ml-2 text-gray-500 hover:text-error"
          onClick={() => editor.deleteTable(id)}
          title="Delete table"
          type="button"
        >
          <XIcon size={14} />
        </button>
      </div>

      {/* Columns */}
      <div className="relative flex flex-col">
        {data.columns.map((col, index) => (
          <div className="group relative flex items-center border-b border-gray-800 px-1 py-1" key={col.id}>
            {/* Target handle (left) */}
            <Handle
              aria-label={`Column ${index + 1} target handle`}
              className="h-[10px]! w-[10px]! rounded-full! border-2! border-gray-600! bg-gray-400!"
              id={columnHandleId(id, col.id, 'target')}
              position={Position.Left}
              role="button"
              style={{ left: -5, top: '50%', transform: 'translateY(-50%)' }}
              type="target"
            />

            <div className="flex flex-1 items-center gap-1 pr-2 pl-2">
              {/* Column name */}
              <div className="min-w-45">
                <TextInput
                  aria-label={`Column ${index + 1} name`}
                  block={false}
                  name={`column-name-${col.id}`}
                  onChange={(value) => editor.updateColumn(id, col.id, { name: value })}
                  size="compact"
                  type="text"
                  value={col.name}
                />
              </div>

              {/* Type dropdown */}
              <div className="min-w-30">
                <SelectInput
                  aria-label={`Column ${index + 1} type`}
                  name={`column-type-${col.id}`}
                  onChange={(value) => editor.updateColumn(id, col.id, { type: value as ColumnType })}
                  options={COLUMN_TYPE_OPTIONS}
                  size="compact"
                  value={col.type}
                />
              </div>
              {/* Constraint toggles */}
              <div className="flex gap-0.5">
                <ConstraintToggle
                  active={col.constraints.isPrimaryKey}
                  color="warning"
                  label="PK"
                  name="Primary key"
                  onClick={() => handleConstraintChange(col, 'isPrimaryKey')}
                />
                <ConstraintToggle
                  active={col.constraints.isForeignKey}
                  color="info"
                  label="FK"
                  name="Foreign key"
                  onClick={() => handleConstraintChange(col, 'isForeignKey')}
                />
                <ConstraintToggle
                  active={!col.constraints.isNullable}
                  color="error"
                  label="NN"
                  name="Not null"
                  onClick={() => handleConstraintChange(col, 'isNullable')}
                />
                <ConstraintToggle
                  active={col.constraints.isUnique}
                  color="success"
                  label="UQ"
                  name="Unique"
                  onClick={() => handleConstraintChange(col, 'isUnique')}
                />
              </div>

              {/* Delete column */}
              <button
                aria-label={`Delete column ${index + 1}`}
                className="ml-auto text-gray-600 opacity-0 transition-opacity group-hover:opacity-100 hover:text-error focus-visible:opacity-100"
                onClick={() => editor.deleteColumn(id, col.id)}
                title="Delete column"
                type="button"
              >
                <XIcon size={12} />
              </button>
            </div>

            {/* Source handle (right) */}
            <Handle
              aria-label={`Column ${index + 1} source handle`}
              className="h-[10px]! w-[10px]! rounded-full! border-2! border-gray-600! bg-gray-400!"
              id={columnHandleId(id, col.id, 'source')}
              position={Position.Right}
              role="button"
              style={{ right: -5, top: '50%', transform: 'translateY(-50%)' }}
              type="source"
            />
          </div>
        ))}
      </div>

      {/* Add Column button */}
      <Button
        block
        data-testid={`add-column-btn-${id}`}
        onClick={() => editor.addColumn(id, NEW_COLUMN)}
        size="small"
        variant="text"
      >
        + Add Column
      </Button>
    </div>
  )
}

export const TableNodeComponent = memo(TableNodeImpl)
