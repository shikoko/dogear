import { useMemo } from "react";
import { blocksOf } from "./lib/links";
import { Words } from "./Words";
import "./styles/wiki-text.css";

/** What an AI wrote under a heading of a page. */
export function WikiText({ text }: { text: string }) {
  const blocks = useMemo(() => blocksOf(text), [text]);
  return (
    <div className="wiki-text">
      {blocks.map((block, index) => {
        if (block.is === "heading") {
          return (
            <h3 key={index}>
              <Words text={block.text} />
            </h3>
          );
        }
        if (block.is === "code") return <pre key={index}>{block.text}</pre>;
        if (block.is === "table") {
          const [head = [], ...rows] = block.rows;
          return (
            <table key={index}>
              <thead>
                <tr>
                  {head.map((cell, at) => (
                    <th key={at}>
                      <Words text={cell} />
                    </th>
                  ))}
                </tr>
              </thead>
              <tbody>
                {rows.map((row, at) => (
                  <tr key={at}>
                    {row.map((cell, at) => (
                      <td key={at}>
                        <Words text={cell} />
                      </td>
                    ))}
                  </tr>
                ))}
              </tbody>
            </table>
          );
        }
        if (block.is === "list") {
          const List = block.numbered ? "ol" : "ul";
          return (
            <List key={index}>
              {block.items.map((item, at) => (
                <li key={at} className={item.deep ? "deep" : undefined}>
                  <Words text={item.text} />
                </li>
              ))}
            </List>
          );
        }
        return (
          <p key={index}>
            <Words text={block.text} />
          </p>
        );
      })}
    </div>
  );
}
