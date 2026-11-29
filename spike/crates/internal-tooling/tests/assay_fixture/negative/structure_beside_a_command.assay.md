> assay self-test fixture; it means nothing. A loop head that carries a command must refuse.

```sh
# looping.sh
while twirl /tmp/sprocket; do
   frob /tmp/sprocket
#} frob sprocket_path
done
```
