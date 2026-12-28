//! Owned library/graveyard search with one captured X and exact entry completion.
use super::*;
use crate::SearchFilter;

pub use rustmage_actions::CombinedSearchSource;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct CombinedOutsideSearch {
    open: bool,
    selected: Option<u16>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct ZoneSearch {
    player: Player,
    source: ObjectRef,
    filter: SearchFilter,
    x: u32,
    maximum_mana_value: Option<u32>,
    counter: Option<CounterKind>,
    haste: bool,
    zones: Option<(bool, bool)>,
    exile: bool,
    selected: Option<ObjectRef>,
    to_hand: bool,
    may_decline_zones: bool,
    outside: Option<CombinedOutsideSearch>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct ZoneSearchView {
    pub player: Player,
    pub filter: SearchFilter,
    pub choosing_zones: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub to_hand: bool,
    pub library: bool,
    pub graveyard: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub exile: bool,
    pub maximum_mana_value: u64,
    pub counter: CounterKind,
    pub counter_amount: u64,
    pub haste: bool,
    pub minimum: u16,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cards: Option<Vec<ObjectView>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selected: Option<ObjectRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outside_open: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outside_cards: Option<Vec<Card>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selected_outside: Option<u16>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn start_zone_search(
        &mut self,
        item: &SpellView,
        filter: SearchFilter,
        maximum_mana_value: Option<u32>,
        counter: Option<CounterKind>,
        haste_at: Option<u32>,
    ) {
        let Some(source) = item.source else {
            return;
        };
        let x = item.x.unwrap_or(0);
        self.state
            .linked_choices
            .get_or_insert_default()
            .zone_search = Some(Box::new(ZoneSearch {
            player: item.controller,
            source: source.object,
            filter,
            x,
            maximum_mana_value,
            counter,
            haste: haste_at.is_some_and(|n| x >= n),
            zones: None,
            exile: false,
            selected: None,
            to_hand: false,
            may_decline_zones: false,
            outside: None,
        }));
        self.state.pending = Pending::LibraryGraveyardSearch {
            player: item.controller,
        };
    }
    pub(super) fn start_zone_hand_search(
        &mut self,
        item: &SpellView,
        filter: SearchFilter,
        may_decline_zones: bool,
    ) {
        self.start_zone_search(item, filter, None, None, None);
        let Some(search) = self
            .state
            .linked_choices
            .as_mut()
            .and_then(|data| data.zone_search.as_mut())
        else {
            return;
        };
        search.to_hand = true;
        search.may_decline_zones = may_decline_zones;
    }
    pub(super) fn start_combined_hand_search(&mut self, item: &SpellView, filter: SearchFilter) {
        self.start_zone_hand_search(item, filter, false);
        if let Some(search) = self
            .state
            .linked_choices
            .as_mut()
            .and_then(|data| data.zone_search.as_mut())
        {
            search.zones = Some((false, false));
            search.outside = Some(CombinedOutsideSearch::default());
        }
    }
    pub(super) fn start_combined_exile_hand_choice(
        &mut self,
        item: &SpellView,
        filter: SearchFilter,
    ) {
        self.start_combined_hand_search(item, filter);
        if let Some(search) = self
            .state
            .linked_choices
            .as_mut()
            .and_then(|data| data.zone_search.as_mut())
        {
            search.exile = true;
        }
    }
    fn zone_search(&self) -> Option<&ZoneSearch> {
        self.state.linked_choices.as_ref()?.zone_search.as_deref()
    }
    fn zone_search_candidate(&self, s: &ZoneSearch, id: CardId) -> bool {
        #[cfg(feature = "test-support")]
        legality_work::choice_check();
        self.zone_search_contains(s, id)
            && self.object_search_filter_matches(s.filter, id)
            && s.maximum_mana_value.is_none_or(|maximum| {
                self.state.objects[id as usize].card.fixed_mana_value() <= u64::from(maximum)
            })
    }
    fn zone_search_contains(&self, s: &ZoneSearch, id: CardId) -> bool {
        let Some(o) = self.state.objects.get(id as usize) else {
            return false;
        };
        let Some((library, graveyard)) = s.zones else {
            return false;
        };
        o.is_card()
            && o.owner == s.player
            && match o.zone {
                Zone::Library => library && self.library_search_contains(s.player, id),
                Zone::Graveyard => graveyard,
                Zone::Exile => s.exile && !self.exiled_face_down(self.object_ref(id)),
                _ => false,
            }
    }
    fn zone_search_selected(&self, s: &ZoneSearch) -> Option<ObjectRef> {
        s.selected
            .filter(|r| self.object_ref(r.card) == *r && self.zone_search_candidate(s, r.card))
    }
    fn zone_search_outside_pool(&self, s: &ZoneSearch) -> &[Card] {
        if s.outside.as_ref().is_some_and(|outside| outside.open) {
            return self
                .state
                .outside_game
                .as_ref()
                .map_or(&[], |state| state.pools[s.player.index()].as_slice());
        }
        &[]
    }
    fn zone_search_outside_selection(&self, s: &ZoneSearch) -> Option<u16> {
        s.outside.as_ref()?.selected.filter(|&index| {
            self.decision_controller(s.player) == s.player
                && self
                    .zone_search_outside_pool(s)
                    .get(usize::from(index))
                    .is_some_and(|&card| s.filter.matches(card))
        })
    }
    fn zone_search_minimum(&self, s: &ZoneSearch) -> u16 {
        // CR701.23b permits failing a hidden qualified search, not a public one.
        u16::from(
            s.zones.is_some_and(|(_, gy)| gy)
                && self.state.objects.iter().enumerate().any(|(id, o)| {
                    o.zone == Zone::Graveyard && self.zone_search_candidate(s, id as CardId)
                }),
        )
    }
    pub(super) fn visit_zone_search(
        &self,
        proposed: Option<&Action>,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let s = self.zone_search().or_rollback("zone search");
        let library_prohibited = self.resolution_library_search_prohibited(s.player, s.player);
        if s.zones.is_none() {
            if s.may_decline_zones
                && emit(Action::ChooseSearchZones {
                    library: false,
                    graveyard: false,
                })
            {
                return true;
            }
            for (library, graveyard) in [(true, false), (false, true), (true, true)] {
                if (!library || !library_prohibited)
                    && emit(Action::ChooseSearchZones { library, graveyard })
                {
                    return true;
                }
            }
            return false;
        }
        let selectable =
            |card| self.zone_search_candidate(s, card) && s.selected != Some(self.object_ref(card));
        if let Some(&Action::ChooseSearch { card }) = proposed {
            return selectable(card) && emit(Action::ChooseSearch { card });
        }
        let (library, graveyard) = match s.zones {
            Some(value) => value,
            None => return false,
        };
        let may_access_outside = self.decision_controller(s.player) == s.player;
        let outside_open = s.outside.as_ref().is_some_and(|outside| outside.open);
        if s.outside.is_some() {
            for (source, open, accessible) in [
                (
                    CombinedSearchSource::Library,
                    library,
                    !s.exile && !library_prohibited,
                ),
                (CombinedSearchSource::Graveyard, graveyard, !s.exile),
                (
                    CombinedSearchSource::Outside,
                    outside_open,
                    may_access_outside,
                ),
            ] {
                if accessible && !open && emit(Action::OpenCombinedSearchSource { source }) {
                    return true;
                }
            }
        }
        let selected_outside = self.zone_search_outside_selection(s);
        // An externally controlled player can decline the inaccessible outside choice
        // without searching either in-game zone.
        if (s.exile
            || library
            || graveyard
            || outside_open
            || s.outside.is_none()
            || !may_access_outside)
            && (self.zone_search_selected(s).is_some()
                || selected_outside.is_some()
                || self.zone_search_minimum(s) == 0)
            && emit(Action::FinishSearch)
        {
            return true;
        }
        for (id, _) in self.state.objects.iter().enumerate() {
            if selectable(id as CardId) && emit(Action::ChooseSearch { card: id as CardId }) {
                return true;
            }
        }
        if may_access_outside {
            for (index, &card) in self.zone_search_outside_pool(s).iter().enumerate() {
                let index = u16::try_from(index).capacity("outside pool bound");
                if s.filter.matches(card)
                    && selected_outside != Some(index)
                    && emit(Action::ChooseCombinedOutsideCard { index })
                {
                    return true;
                }
            }
        }
        false
    }
    pub(super) fn choose_search_zones(&mut self, library: bool, graveyard: bool) {
        if library {
            let player = self.zone_search().or_rollback("zone search").player;
            self.begin_library_search_window(player, player);
        }
        self.state
            .linked_choices
            .as_mut()
            .or_rollback("linked choice")
            .zone_search
            .as_mut()
            .or_rollback("zone search")
            .zones = Some((library, graveyard));
    }
    pub(super) fn has_zone_search(&self) -> bool {
        self.zone_search().is_some()
    }
    pub(super) fn open_combined_search_source(&mut self, source: CombinedSearchSource) {
        if source == CombinedSearchSource::Library {
            let player = self.zone_search().or_rollback("zone search").player;
            self.begin_library_search_window(player, player);
        }
        let s = self
            .state
            .linked_choices
            .as_mut()
            .or_rollback("linked choice")
            .zone_search
            .as_mut()
            .or_rollback("zone search");
        let zones = s.zones.as_mut().or_rollback("zones");
        match source {
            CombinedSearchSource::Library => zones.0 = true,
            CombinedSearchSource::Graveyard => zones.1 = true,
            CombinedSearchSource::Outside => s.outside.as_mut().or_rollback("outside").open = true,
        }
    }
    pub(super) fn choose_zone_search_card(&mut self, id: CardId) {
        let reference = self.object_ref(id);
        let s = self
            .state
            .linked_choices
            .as_mut()
            .or_rollback("linked choice")
            .zone_search
            .as_mut()
            .or_rollback("zone search");
        s.selected = Some(reference);
        if let Some(outside) = &mut s.outside {
            outside.selected = None;
        }
    }
    pub(super) fn choose_combined_outside_card(&mut self, index: u16) {
        let s = self
            .state
            .linked_choices
            .as_mut()
            .or_rollback("linked choice")
            .zone_search
            .as_mut()
            .or_rollback("zone search");
        s.selected = None;
        s.outside.as_mut().or_rollback("outside").selected = Some(index);
    }
    pub(super) fn finish_zone_search(&mut self) {
        let s = self.zone_search().or_rollback("zone search");
        let selected = self.zone_search_selected(s);
        let selected_outside = self.zone_search_outside_selection(s);
        let s = self
            .state
            .linked_choices
            .as_mut()
            .or_rollback("linked choice")
            .zone_search
            .take()
            .or_rollback("zone search");
        let library = s.zones.or_rollback("zones").0;
        if library {
            self.clear_library_search_window();
            self.library_searched(s.player);
        }
        if let Some(index) = selected_outside {
            self.admit_combined_search_card(s.player, index, library);
            return;
        }
        let moves = selected
            .into_iter()
            .map(|r| {
                let mut m = self.entry_move(
                    r.card,
                    if s.to_hand {
                        Zone::Hand
                    } else {
                        Zone::Battlefield
                    },
                    false,
                );
                if s.to_hand {
                    m.reveal_hand = true;
                    m.public_origin = s.outside.is_some();
                } else if let Some(counter) = s.counter {
                    m.effect_counter = Some((counter, u64::from(s.x)));
                }
                if s.haste {
                    m.keywords_after = Some((s.source, Keywords::HASTE));
                }
                m
            })
            .collect();
        self.stage_entries(moves, library.then_some(s.player));
        self.run_program();
    }
    pub(super) fn zone_search_view(&self, viewer: Player) -> Option<ZoneSearchView> {
        let s = self.zone_search()?;
        let (library, graveyard) = s.zones.unwrap_or((false, false));
        let entitled = self.shares_information(viewer, s.player);
        let (minimum, selected) = self.choice_hint(|| {
            Some((
                self.zone_search_minimum(s),
                entitled.then(|| self.zone_search_selected(s)).flatten(),
            ))
        })?;
        Some(ZoneSearchView {
            player: s.player,
            filter: s.filter,
            choosing_zones: s.zones.is_none(),
            to_hand: s.to_hand,
            library,
            graveyard,
            exile: s.exile,
            maximum_mana_value: s.maximum_mana_value.map_or(u64::MAX, u64::from),
            counter: s.counter.unwrap_or(CounterKind::PlusOne),
            counter_amount: s.counter.map_or(0, |_| u64::from(s.x)),
            haste: s.haste,
            minimum,
            cards: (entitled && s.zones.is_some()).then(|| {
                self.state
                    .objects
                    .iter()
                    .enumerate()
                    .filter(|(id, _)| self.zone_search_contains(s, *id as CardId))
                    .map(|(id, _)| self.object_view(id as CardId))
                    .collect()
            }),
            selected,
            outside_open: s.outside.as_ref().map(|outside| outside.open),
            // CR 724.4 only shares information within the game.
            outside_cards: (viewer == s.player
                && s.outside.as_ref().is_some_and(|outside| outside.open))
            .then(|| self.zone_search_outside_pool(s).to_vec()),
            selected_outside: (viewer == s.player)
                .then(|| self.zone_search_outside_selection(s))
                .flatten(),
        })
    }
}
