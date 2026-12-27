//! Source-independent copy replacements that apply across a simultaneous entry.
use super::*;
use ability_world::CharacteristicWorld;
use entries::EntryMove;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct NextEntryCopyView {
    pub effect: u64,
    pub model: ObjectRef,
    pub kinds: u16,
    /// Copiable characteristics frozen before this exact model left the battlefield.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_known: Option<CopyRecipe>,
}

impl NextEntryCopyView {
    fn model_is_present<W: CharacteristicWorld + ?Sized>(self, world: &W) -> bool {
        world.reference(self.model.card) == self.model
            && world.object(self.model.card).zone == Zone::Battlefield
    }

    pub(super) fn blueprint<W: CharacteristicWorld + ?Sized>(
        self,
        world: &W,
        live: impl FnOnce(ObjectRef) -> CopyRecipe,
    ) -> CopyRecipe {
        if self.model_is_present(world) {
            live(self.model)
        } else {
            self.last_known
                .or_rollback("the unavailable exact model was sampled before leaving")
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn rows<W: CharacteristicWorld + ?Sized>(world: &W) -> &[NextEntryCopyView] {
    world
        .roles()
        .and_then(|roles| roles.next_entry_copies.as_ref())
        .map_or(&[], |rows| rows.as_slice())
}

fn applicable_kinds<W: CharacteristicWorld + ?Sized>(
    world: &W,
    movement: &EntryMove,
    preview: impl FnOnce(&EntryMove) -> Option<ObjectView>,
) -> u16 {
    if movement.destination != Zone::Battlefield
        || movement.before.zone == Zone::Battlefield
        || movement.skipped
    {
        return 0;
    }
    if movement.requires_characteristic_preview(world) {
        preview(&movement.replacement_preview()).map_or_else(|| movement.entry_kinds(), |v| v.kinds)
    } else {
        movement.entry_kinds()
    }
}

fn applied(movement: &EntryMove) -> &[u64] {
    movement
        .copy_preparation
        .as_ref()
        .map_or(&[], |p| p.external.as_slice())
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn applicable<'a, W: CharacteristicWorld + ?Sized>(
    world: &'a W,
    movement: &EntryMove,
    preview: impl FnOnce(&EntryMove) -> Option<ObjectView>,
) -> Vec<&'a NextEntryCopyView> {
    let rows = rows(world);
    if rows.is_empty() {
        return Vec::new();
    }
    let kinds = applicable_kinds(world, movement, preview);
    if kinds == 0 {
        return Vec::new();
    }
    let mut used = linear::IdSet::default();
    let prior = applied(movement);
    legality_work::relation_reads(prior.len() + rows.len());
    for &id in prior {
        used.insert(id);
    }
    rows.iter()
        .filter(|row| kinds & row.kinds != 0 && !used.contains(row.effect))
        .collect()
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn current_index<W: CharacteristicWorld + ?Sized>(
    world: &W,
    moves: &[EntryMove],
    active: Player,
    preview: impl Fn(&EntryMove) -> Option<ObjectView>,
) -> Option<usize> {
    // All simultaneous entrants share the effects, but each can
    // have used a different subset. Count by card-type bit and
    // subtract only the effects applied to this particular entrant.
    // This visits the effect table once, even for a large cohort.
    let offers = rows(world);
    let mut counts = [0usize; u16::BITS as usize];
    let mut by_effect = linear::IdIndex::default();
    legality_work::relation_reads(offers.len());
    for (i, row) in offers.iter().enumerate() {
        by_effect.insert(u128::from(row.effect), i);
        for (bit, n) in counts.iter_mut().enumerate() {
            *n += usize::from(row.kinds & (1 << bit) != 0);
        }
    }
    let needs = |m: &EntryMove| {
        if entry_copies::needs_copy(world, m) {
            return true;
        }
        if offers.is_empty() {
            return false;
        }
        let kinds = applicable_kinds(world, m, &preview);
        if kinds == 0 {
            return false;
        }
        let mut left = counts;
        let prior = applied(m);
        legality_work::relation_reads(prior.len());
        for &id in prior {
            if let Some(i) = by_effect.get(u128::from(id)) {
                for (bit, n) in left.iter_mut().enumerate() {
                    // Each serial can be applied to each entrant only once.
                    if offers[i].kinds & (1 << bit) != 0 {
                        *n -= 1;
                    }
                }
            }
        }
        left.iter()
            .enumerate()
            .any(|(bit, &n)| n != 0 && kinds & (1 << bit) != 0)
    };
    // APNAP, then batch order. A later entrant cannot displace
    // the first applicable one for the same controller.
    let moves = legality_work::rows(moves);
    [active, active.other()].into_iter().find_map(|player| {
        moves
            .iter()
            .position(|m| m.controller == player && needs(m))
    })
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn apply(movement: &mut EntryMove, row: NextEntryCopyView, recipe: CopyRecipe) {
    if movement.face_down.is_some() {
        movement
            .copy_preparation
            .get_or_insert_default()
            .masked_recipe = Some(Box::new(recipe));
    } else {
        entry_copies::replace_blueprint(movement, recipe);
    }
    let copy = movement
        .copy_preparation
        .as_mut()
        .or_rollback("copy preparation");
    copy.origin = Some(row.model);
    copy.external.push(row.effect);
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn retire_used(roles: &mut roles::RoleState, moves: &[EntryMove]) {
    if let Some(rows) = &mut roles.next_entry_copies {
        let mut used = linear::IdSet::default();
        for m in legality_work::rows(moves) {
            for &id in applied(m) {
                used.insert(id);
            }
        }
        if used.len() == 0 {
            return;
        }
        rows.retain(|row| !used.contains(row.effect));
        if rows.is_empty() {
            roles.next_entry_copies = None;
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn watches<W: CharacteristicWorld + ?Sized>(world: &W, object: ObjectRef) -> bool {
    rows(world).iter().any(|row| row.model == object)
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn freeze(roles: &mut roles::RoleState, object: ObjectRef, recipe: CopyRecipe) {
    if let Some(rows) = &mut roles.next_entry_copies {
        for row in rows.iter_mut().filter(|row| row.model == object) {
            row.last_known = Some(recipe);
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn next_entry_copy_view(&self) -> Vec<NextEntryCopyView> {
        rows(self)
            .iter()
            .copied()
            .map(|mut row| {
                if row.model_is_present(self) {
                    row.last_known = None;
                }
                row
            })
            .collect()
    }
    pub(super) fn register_next_entry_copy(&mut self, model: ObjectRef, kinds: u16) {
        let roles = self.state.roles.get_or_insert_default();
        let effect = roles.next_acquisition();
        roles
            .next_entry_copies
            .get_or_insert_default()
            .push(NextEntryCopyView {
                effect,
                model,
                kinds,
                last_known: None,
            });
    }
    pub(super) fn capture_next_entry_copy_departure(&mut self, before: &ObjectView) {
        if before.zone == Zone::Battlefield && watches(self, before.reference) {
            let recipe = self.copiable_recipe(before.reference);
            freeze(
                self.state.roles.as_mut().or_rollback("active roles"),
                before.reference,
                recipe,
            );
        }
    }
    pub(super) fn apply_next_entry_copy(&mut self, index: usize, effect: u64) {
        let row = *rows(self)
            .iter()
            .find(|row| row.effect == effect)
            .or_rollback("apply next entry copy");
        let recipe = row.blueprint(self, |object| self.copiable_recipe(object));
        apply(
            &mut self
                .state
                .entry_batch
                .as_mut()
                .or_rollback("entry batch")
                .moves[index],
            row,
            recipe,
        );
        self.replace_entry_controller_after_copy(index);
    }
}
