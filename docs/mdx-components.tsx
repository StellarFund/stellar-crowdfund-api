import type { MDXComponents } from "mdx/types";
import CalloutBox from "@/components/CalloutBox";
import ApiEndpoint from "@/components/ApiEndpoint";
import CodeBlock from "@/components/CodeBlock";

/**
 * Registers the elements + components available to every `page.mdx` in
 * `app/docs/**` without an explicit import, per the Next.js App Router
 * MDX convention (https://nextjs.org/docs/app/building-your-application/configuring/mdx).
 */
export function useMDXComponents(components: MDXComponents): MDXComponents {
  return {
    pre: (props) => <CodeBlock>{props.children}</CodeBlock>,
    CalloutBox,
    ApiEndpoint,
    CodeBlock,
    ...components,
  };
}
