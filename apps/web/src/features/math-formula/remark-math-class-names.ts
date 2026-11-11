import type { ProsePlugin } from '@ishtar-sink/vega/prose';

interface MathNode {
  type: string;
  children?: MathNode[];
  data?: {
    hProperties?: Record<string, unknown>;
    hChildren?: Array<{ properties?: Record<string, unknown> }>;
  };
}

const INLINE_CLASS = 'language-math-inline';
const DISPLAY_CLASS = 'language-math-display';

function markNode(node: MathNode) {
  if (node.type === 'inlineMath') {
    node.data = {
      ...node.data,
      hProperties: { ...node.data?.hProperties, className: [INLINE_CLASS] },
    };
    return;
  }
  const code = node.type === 'math' ? node.data?.hChildren?.[0] : undefined;
  if (code) code.properties = { ...code.properties, className: [DISPLAY_CLASS] };
}

function markTree(node: MathNode) {
  markNode(node);
  node.children?.forEach(markTree);
}

/** O `PROSE_SCHEMA` da Vega só deixa passar `language-*` no `code`, então as classes `math-*` do remark-math são trocadas. */
export const remarkMathClassNames: ProsePlugin = () => (tree: MathNode) => {
  markTree(tree);
};
