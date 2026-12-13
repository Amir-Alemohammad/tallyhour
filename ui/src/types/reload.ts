/** A view that can refetch its data after an entry changed elsewhere. */
export interface Reloadable {
  reload(): Promise<void>;
}
