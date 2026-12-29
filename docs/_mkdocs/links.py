"""The pages are written for GitHub, where a link can leave the folder docs (../NOTICE) or name a folder (releases/). On the website such links go to GitHub."""
import os, re

def on_page_markdown(markdown, page, config, files):
    here = os.path.dirname(page.file.src_uri)
    def out(m):
        path, mark, anchor = m[1].partition('#')
        if not path or re.match(r'[a-z]+:', path): return m[0]
        p = os.path.normpath(os.path.join('docs', here, path)); full = os.path.join(config.docs_dir, '..', p)
        if not os.path.exists(full) or p.startswith('docs/') and not os.path.isdir(full): return m[0]
        return f"]({config.repo_url.rstrip('/')}/{'tree' if os.path.isdir(full) else 'blob'}/main/{p}{mark}{anchor})"
    return re.sub(r'\]\(([^)\s]+)\)', out, markdown)
