import type { CurrentUser } from "#hey-api/types.gen";

export default async function (): Promise<globalThis.Ref<CurrentUser>> {
  const currentUser = useState<CurrentUser>("currentUser");
  if (!currentUser.value) {
    currentUser.value = await getUsersMe({ composable: "$fetch" });
  }
  return currentUser;
}
