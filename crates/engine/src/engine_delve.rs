//! Delve is an alternative payment for locked generic mana, never mana production
//! or a cost reduction. It shares the ordinary mana contributor transaction.
use super::*;
use crate::cards::StaticAbilityFragment;
use ability_world::CharacteristicWorld;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl SpellView {
    /// Exact characteristics of exiled delve fuel relevant to this spell.
    pub fn delved_keywords(&self) -> Keywords {
        self.mana_provenance
            .as_ref()
            .and_then(|receipt| receipt.delved_keywords)
            .unwrap_or(Keywords::NONE)
    }

    pub(super) fn record_delved_keywords(&mut self, keywords: Keywords) {
        if keywords != Keywords::NONE {
            self.mana_provenance.get_or_insert_default().delved_keywords = Some(keywords);
        }
    }
}

// The receipt belongs to the permanent, not to its copiable values. Keep
// sparse exact records only for payments with qualifying characteristics.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl roles::RoleState {
    pub(super) fn delved_keywords(&self, source: ObjectRef) -> Keywords {
        self.delved_keywords
            .as_ref()
            .and_then(|rows| {
                rows.search_ordered_key(&source, |row| row.0)
                    .ok()
                    .map(|i| rows[i].1)
            })
            .unwrap_or(Keywords::NONE)
    }

    pub(super) fn record_delved_keywords(&mut self, source: ObjectRef, keywords: Keywords) {
        let rows = self.delved_keywords.get_or_insert_default();
        match rows.search_ordered_key(&source, |row| row.0) {
            Ok(i) => rows[i].1 = keywords,
            Err(i) => rows.insert(i, (source, keywords)),
        }
    }

    pub(super) fn forget_delved_keywords(&mut self, source: ObjectRef) {
        if let Some(rows) = &mut self.delved_keywords
            && let Ok(i) = rows.search_ordered_key(&source, |row| row.0)
        {
            rows.remove(i);
            if rows.is_empty() {
                self.delved_keywords = None;
            }
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn potential<W: CharacteristicWorld + ?Sized>(world: &W, card: Card) -> bool {
    card.has_delve()
        || world.static_sources().iter().any(|&id| {
            world
                .object(id)
                .card
                .static_fragments()
                .any(|f| matches!(f, StaticAbilityFragment::SpellDelve(_)))
        })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn item_potential<W: CharacteristicWorld + ?Sized>(world: &W, item: &SpellView) -> bool {
    item.kind == StackKind::Spell
        && item
            .source
            .is_some_and(|source| potential(world, source.card))
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn available<W: CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
    card: Card,
) -> bool {
    card.has_delve()
        || cast_origins::has_fragment(
            world,
            player,
            |fragment| matches!(fragment, StaticAbilityFragment::SpellDelve(filter) if filter.matches(card)),
        )
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn eligible<W: CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
    object: ObjectRef,
    source: Option<ObjectRef>,
) -> bool {
    is_material(world, player, object, source) && !world.graveyard_exiles_prohibited()
}
/// Callers checking a group already checked the graveyard prohibition.
pub(super) fn is_material<W: CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
    object: ObjectRef,
    source: Option<ObjectRef>,
) -> bool {
    if world
        .game()
        .state
        .objects
        .get(object.card as usize)
        .is_none()
        || source == Some(object)
    {
        return false;
    }
    let card = world.object(object.card);
    world.reference(object.card) == object
        && card.zone == Zone::Graveyard
        && card.owner == player
        && card.is_card()
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn count<W: CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
    source: Option<ObjectRef>,
    excluded: &[ObjectRef],
) -> u64 {
    if world.graveyard_exiles_prohibited() {
        return 0;
    }
    let excluded = linear::IdSet::objects(excluded);
    (0..world.game().state.objects.len())
        .filter(|&id| {
            let object = world.reference(id as CardId);
            !excluded.contains(linear::identity(Some(object)))
                && is_material(world, player, object, source)
        })
        .count() as u64
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct DelveChoiceView {
    pub spell: ObjectRef,
    pub selected: Vec<ObjectRef>,
    pub remaining: ManaCost,
    pub can_pay: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn item_delve(&self, item: &SpellView) -> bool {
        item.kind == StackKind::Spell
            && item
                .source
                .is_some_and(|source| available(self, item.controller, source.card))
    }
    pub fn delve_choice(&self) -> Option<DelveChoiceView> {
        if !matches!(
            self.state.pending,
            Pending::Convoke { .. }
                | Pending::Improvise { .. }
                | Pending::Delve { .. }
                | Pending::Waterbend { .. }
        ) {
            return None;
        }
        let a = self.state.announcing.as_ref()?;
        let frame = a.convoke.as_ref()?;
        self.choice_hint(|| {
            if !self.item_delve(&a.item) && frame.delved.is_empty() {
                return None;
            }
            Some(DelveChoiceView {
                spell: a.item.source?.object,
                selected: frame.delved.to_vec(),
                remaining: frame.remaining,
                can_pay: self.mana_payment_domain().is_some(),
            })
        })
    }
    pub(super) fn choose_delver(&mut self, object: ObjectRef) {
        let frame = self
            .state
            .announcing
            .as_mut()
            .or_rollback("active announcement")
            .convoke
            .as_mut()
            .or_rollback("convoke");
        frame.remaining.generic = frame
            .remaining
            .generic
            .checked_sub(1)
            .or_rollback("generic delve share");
        frame.delved.push(object);
    }
    pub(super) fn pay_mana_contributors(&mut self, a: &mut Announcement) {
        let Some(frame) = &mut a.convoke else {
            return;
        };
        if !frame.selected.is_empty() {
            a.item
                .record_convokers(frame.selected.iter().map(|choice| choice.object).collect());
        }
        let taps = frame
            .objects()
            .iter()
            .map(|object| object.card)
            .collect::<Vec<_>>();
        self.tap_objects_as(a.item.controller, &taps);
        let delved = std::mem::take(&mut frame.delved);
        if !delved.is_empty() {
            assert!(
                !self.graveyard_exiles_prohibited()
                    && delved.iter().all(|&object| is_material(
                        self,
                        a.item.controller,
                        object,
                        a.item.source.map(|s| s.object)
                    )),
                "selected delve payment became illegal"
            );
            let ids = delved.iter().map(|object| object.card).collect::<Vec<_>>();
            let events = self.move_objects_raw(&ids, Zone::Exile);
            // Only actual creature cards exiled for this spell count. The receipt
            // follows the spell, even if the paid cards later change zones.
            let allowed = a.item.source.map_or(Keywords::NONE, |source| {
                source
                    .card
                    .static_fragments()
                    .fold(Keywords::NONE, |allowed, fragment| {
                        if let StaticAbilityFragment::DelvedCreatureKeywords(mask) = fragment {
                            allowed.union(*mask)
                        } else {
                            allowed
                        }
                    })
            });
            if allowed != Keywords::NONE && a.item.cast.is_some() {
                let mut keywords = Keywords::NONE;
                let world = self.characteristic_query();
                for event in &events {
                    let id = event.after.card;
                    if !event.moved
                        || event.destination != Zone::Exile
                        || !world.object(id).is_card()
                        || world.kinds(id) & 1 == 0
                    {
                        continue;
                    }
                    let mut donated = world.intrinsic_keywords(id);
                    for fragment in world.definition(id).static_fragments() {
                        if let StaticAbilityFragment::QualifiedHexproof(filter) = fragment {
                            donated = donated.union(filter.hexproof_keyword());
                        }
                    }
                    keywords = keywords.union(donated.intersection(allowed));
                }
                a.item.record_delved_keywords(keywords);
            }
            self.finish_zone_events(&events, &[]);
        }
    }
}
