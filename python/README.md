# sysregister

The Python client for SysRegister, the enforced system of record. Python 3.11 or newer.

```sh
pip install sysregister
```

```python
import os
import sysregister

db = sysregister.sreg(url="https://<label>.sysregister.dev", secret_key=os.environ["SREG_SECRET_KEY"])
outcome = db.deploy(definitions_text, "sandbox")
note = db.kind("Note").start({"status": "draft"})
```

- Configuration, every call, nodes, many-part acts, the errors and the routes the client covers: https://docs.sysregister.com/pages/sdk-python.html
- The quickstart: https://docs.sysregister.com/pages/quickstart.html
- Every refusal code: https://docs.sysregister.com/pages/refusals.html
- What SysRegister does not offer yet: https://docs.sysregister.com/pages/work-in-progress.html
