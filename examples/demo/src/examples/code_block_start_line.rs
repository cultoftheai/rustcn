use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const CODE: &str = r#"  if (!session) {
    redirect("/login")
  }

  const projects = await db.project.findMany({
    where: { ownerId: session.user.id },
    orderBy: { updatedAt: "desc" },
  })

  return <ProjectList projects={projects} />
}"#;

pub fn code_block_start_line() -> impl IntoElement {
    markup! {
        <div w_full max_w={px(448.)}>
            <CodeBlock>
                <CodeBlockHeader>
                    <CodeBlockTitle>"app/dashboard/page.tsx"</CodeBlockTitle>
                </CodeBlockHeader>
                <CodeBlockContent line_numbers=true start_line=995>{CODE}</CodeBlockContent>
            </CodeBlock>
        </div>
    }
}
