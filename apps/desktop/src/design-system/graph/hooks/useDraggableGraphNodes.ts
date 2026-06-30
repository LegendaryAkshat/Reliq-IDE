import { useCallback, useEffect, useRef, useState } from "react";

import { useEdgesState, useNodesState, type Edge, type Node, type OnNodeDrag } from "@xyflow/react";

const SNAP_GRID = 8;

function snapToGrid(value: number): number {
  return Math.round(value / SNAP_GRID) * SNAP_GRID;
}

function mergeNodes(incoming: Node[], current: Node[], pinnedIds: Set<string>): Node[] {
  const currentById = new Map(current.map((n) => [n.id, n]));
  return incoming.map((node) => {
    const prev = currentById.get(node.id);
    if (prev && pinnedIds.has(node.id)) {
      return {
        ...node,
        position: prev.position,
      };
    }
    return node;
  });
}

export function useDraggableGraphNodes(incomingNodes: Node[], incomingEdges: Edge[]) {
  const [nodes, setNodes, onNodesChange] = useNodesState<Node>(incomingNodes);
  const [edges, setEdges, onEdgesChange] = useEdgesState<Edge>(incomingEdges);
  const pinnedIdsRef = useRef<Set<string>>(new Set());
  const [resetTick, setResetTick] = useState(0);
  const incomingKeyRef = useRef("");

  const incomingKey = incomingNodes.map((n) => n.id).join("|");

  useEffect(() => {
    const keyChanged = incomingKeyRef.current !== incomingKey;
    incomingKeyRef.current = incomingKey;

    if (keyChanged && resetTick === 0) {
      pinnedIdsRef.current = new Set();
    }

    setNodes((current) => {
      if (resetTick > 0) {
        return incomingNodes;
      }
      return mergeNodes(incomingNodes, current, pinnedIdsRef.current);
    });
    setEdges(incomingEdges);
  }, [incomingNodes, incomingEdges, incomingKey, resetTick, setNodes, setEdges]);

  const onNodeDragStop: OnNodeDrag = useCallback(
    (_, node) => {
      pinnedIdsRef.current.add(node.id);
      setNodes((nds) =>
        nds.map((n) =>
          n.id === node.id
            ? {
                ...n,
                position: {
                  x: snapToGrid(n.position.x),
                  y: snapToGrid(n.position.y),
                },
              }
            : n,
        ),
      );
    },
    [setNodes],
  );

  const resetPositions = useCallback(() => {
    pinnedIdsRef.current = new Set();
    setResetTick((t) => t + 1);
    setNodes(incomingNodes);
    window.setTimeout(() => setResetTick(0), 0);
  }, [incomingNodes, setNodes]);

  return {
    nodes,
    edges,
    onNodesChange,
    onEdgesChange,
    onNodeDragStop,
    resetPositions,
    pinnedIds: pinnedIdsRef,
  };
}

export function mergeLayoutWithPinned(layouted: Node[], pinnedIds: Set<string>, previous: Node[]): Node[] {
  const prevById = new Map(previous.map((n) => [n.id, n]));
  return layouted.map((node) => {
    if (pinnedIds.has(node.id)) {
      const prev = prevById.get(node.id);
      if (prev) return { ...node, position: prev.position };
    }
    return node;
  });
}
