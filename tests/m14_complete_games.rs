//! Deterministic Magic 2014 games with card outcomes verified from player observations.
use rustmage::*;
use rustmage_core::cards::{CastFilter, colors};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[path = "support/complete_games.rs"]
mod complete_games;
use complete_games::*;

const SET: &str = include_str!("../data/sets/m14.json");
const DECKS: &str = include_str!("../data/decks/m14-set.json");
const MEMBERS: usize = 234;

const HIVE: &str = "Hive Stirrings produced two colorless Slivers";
const BOOST: &str = "A Sliver entering improved another Sliver its controller owned";
const THORNS: &str = "An attacking Sliver dealt damage using Thorncaster Sliver's grant";
const MANA: &str = "A Sliver tapped for colored mana from Manaweft Sliver";
const PRIEST: &str = "Banisher Priest exiled an opposing creature";
const THUNE: &str = "Archangel of Thune added a counter to each friendly creature";
const HYDRA: &str = "An attacking Kalonian Hydra doubled its counters";
const CAT: &str = "An enchantment entering led to a Cat from Ajani's Chosen";
const BIRTH: &str = "Molten Birth created two Elementals and moved to hand or graveyard";
const PYROMANCER: &str = "Young Pyromancer made an Elemental before the spell resolved";
const DOOM: &str = "Doom Blade destroyed an opposing nonblack creature";
const DRAW: &str = "Divination drew two cards from its controller's library";
const CAULDRON: &str = "Bubbling Cauldron turned a sacrifice into four life";
const SPORES: &str = "A land entering triggered Sporemound to create a Saproling";

fn object(view: &Observation, id: CardId) -> Option<&ObjectView> {
    view.objects.iter().find(|row| row.id == id)
}

fn exact(view: &Observation, reference: ObjectRef) -> Option<&ObjectView> {
    object(view, reference.card).filter(|row| row.reference == reference)
}

fn creatures(view: &Observation, player: Player) -> impl Iterator<Item = &ObjectView> {
    view.objects
        .iter()
        .filter(move |o| o.zone == Zone::Battlefield && o.controller == player && o.is_creature())
}

struct Resolution<'a> {
    before: &'a Observation,
    after: &'a Observation,
    packet: &'a SpellView,
    source: ObjectRef,
    name: &'static str,
}

impl<'a> Resolution<'a> {
    fn completed(before: &'a Observation, after: &'a Observation, action: &Action) -> Option<Self> {
        let packet = before.resolving.as_ref().or_else(|| {
            matches!(action, Action::Pass)
                .then(|| before.stack.last())
                .flatten()
        })?;
        if packet.is_copy
            || after
                .stack
                .iter()
                .chain(after.resolving.as_ref())
                .any(|next| next.id == packet.id)
        {
            return None;
        }
        let (source, card) = packet.source_identity()?;
        Some(Self {
            before,
            after,
            packet,
            source,
            name: card.name(),
        })
    }

    fn tokens(&self, subtype: &str, expected: usize) -> Option<Value> {
        let tokens: Vec<_> = creatures(self.after, self.packet.controller)
            .filter(|row| {
                row.is_token()
                    && row.has_subtype(subtype)
                    && exact(self.before, row.reference).is_none()
            })
            .collect();
        if tokens.is_empty() {
            // An intervening choice can separate token creation from completion.
            return None;
        }
        assert_eq!(tokens.len(), expected);
        for token in &tokens {
            assert!(token.entered_this_turn);
            match subtype {
                "Sliver" => assert_eq!(token.colors, 0),
                "Elemental" | "Saproling" => assert_eq!((token.power, token.toughness), (1, 1)),
                _ => unreachable!(),
            }
        }
        Some(
            json!({"subtype":subtype,"created":tokens.iter().map(|o|o.reference).collect::<Vec<_>>()}),
        )
    }

    fn removal(&self, destination: Zone) -> Option<Value> {
        let reference = self.packet.targets.first()?.object?;
        let old = exact(self.before, reference)?;
        if old.controller == self.packet.controller
            || !old.is_creature()
            || old.zone != Zone::Battlefield
            || old.is_token()
        {
            return None;
        }
        if destination == Zone::Graveyard {
            assert_eq!(old.colors & colors::BLACK, 0);
        } else {
            exact(self.after, self.source).filter(|row| row.zone == Zone::Battlefield)?;
        }
        let new = object(self.after, reference.card)?;
        assert_eq!(new.zone, destination);
        assert_ne!(new.reference, reference);
        Some(
            json!({"creature":reference,"name":old.name,"destination":destination,"new":new.reference}),
        )
    }

    fn boost(&self) -> Option<Value> {
        let delta = if self.name == "Megantic Sliver" { 3 } else { 1 };
        let lord = object(self.after, self.source.card).filter(|o| o.zone == Zone::Battlefield)?;
        let old =
            creatures(self.before, self.packet.controller).find(|o| o.has_subtype("Sliver"))?;
        let new = exact(self.after, old.reference)?;
        assert_eq!(
            (new.power, new.toughness),
            (old.power + delta, old.toughness + delta)
        );
        for enemy in creatures(self.before, self.packet.controller.other())
            .filter(|o| o.has_subtype("Sliver"))
        {
            let current = exact(self.after, enemy.reference)?;
            assert_eq!(
                (current.power, current.toughness),
                (enemy.power, enemy.toughness)
            );
        }
        Some(
            json!({"lord":lord.reference,"recipient":old.reference,"bonus":delta,"power":[old.power,new.power]}),
        )
    }

    fn spell(&self) -> Option<(&'static str, Value)> {
        let seat = self.packet.controller.index();
        Some(match self.name {
            "Hive Stirrings" => (HIVE, self.tokens("Sliver", 2)?),
            "Predatory Sliver" | "Megantic Sliver" => (BOOST, self.boost()?),
            "Doom Blade" => (DOOM, self.removal(Zone::Graveyard)?),
            "Molten Birth" => {
                let tokens = self.tokens("Elemental", 2)?;
                let card = object(self.after, self.source.card)?;
                assert!(matches!(card.zone, Zone::Hand | Zone::Graveyard));
                (BIRTH, json!({"tokens":tokens,"zone":card.zone}))
            }
            "Divination" => {
                let from = &self.before.players[seat];
                let to = &self.after.players[seat];
                if from.library_count < 2 {
                    return None;
                }
                assert_eq!(from.hand_count + 2, to.hand_count);
                assert_eq!(from.library_count, to.library_count + 2);
                assert_eq!(from.cards_drawn_this_turn + 2, to.cards_drawn_this_turn);
                (
                    DRAW,
                    json!({"hand":[from.hand_count,to.hand_count],"library":[from.library_count,to.library_count]}),
                )
            }
            _ => return None,
        })
    }

    fn triggered(&self) -> Option<(&'static str, Value)> {
        let player = self.packet.controller;
        if let Some(grant) = self.packet.attachment_trigger.as_ref()
            && grant.granting_card.name() == "Thorncaster Sliver"
            && self.packet.targets.first()?.target == Target::Player(player.other())
        {
            let opponent = player.other().index();
            assert!(grant.granted);
            assert_eq!(grant.recipient, self.source);
            let attacker = exact(self.before, self.source)?;
            assert!(attacker.attacking && attacker.has_subtype("Sliver"));
            assert_eq!(
                self.after.players[opponent].damage_received_this_turn,
                self.before.players[opponent].damage_received_this_turn + 1
            );
            let lost = self.before.players[opponent].life - self.after.players[opponent].life;
            assert_eq!(lost, 1);
            return Some((
                THORNS,
                json!({"grantor":grant.grantor,"attacker":self.source,"damage":lost}),
            ));
        }
        Some(match self.name {
            "Banisher Priest" => (PRIEST, self.removal(Zone::Exile)?),
            "Kalonian Hydra" => {
                let old = exact(self.before, self.source)
                    .filter(|o| o.attacking && o.counters.plus_one > 0)?;
                let new = exact(self.after, self.source)?;
                assert_eq!(new.counters.plus_one, 2 * old.counters.plus_one);
                (
                    HYDRA,
                    json!({"counters":[old.counters.plus_one,new.counters.plus_one]}),
                )
            }
            "Archangel of Thune" => {
                let mut gained = Vec::new();
                for old in creatures(self.before, player) {
                    let new = exact(self.after, old.reference)?;
                    assert_eq!(new.counters.plus_one, old.counters.plus_one + 1);
                    gained.push((old.reference, old.counters.plus_one, new.counters.plus_one));
                }
                if gained.is_empty() {
                    return None;
                }
                (THUNE, json!({"creatures":gained}))
            }
            "Sporemound" => {
                let land = exact(self.before, self.packet.entering_object?)?;
                assert_eq!(land.controller, player);
                assert!(
                    land.zone == Zone::Battlefield && land.card.is_land() && land.entered_this_turn
                );
                (
                    SPORES,
                    json!({"land":land.reference, "effect":self.tokens("Saproling", 1)?}),
                )
            }
            "Young Pyromancer" => {
                let spell = self
                    .after
                    .stack
                    .iter()
                    .rev()
                    .find(|item| item.kind == StackKind::Spell)?;
                let (_, card) = spell.source_identity()?;
                if spell.is_copy
                    || spell.controller != player
                    || !CastFilter::InstantSorcery.matches(card)
                    || !self.before.stack.iter().any(|old| old.id == spell.id)
                {
                    return None;
                }
                (
                    PYROMANCER,
                    json!({"spell":spell.id,"name":card.name(),"effect":self.tokens("Elemental",1)?}),
                )
            }
            _ => return None,
        })
    }

    fn outcome(&self, payments: &mut BTreeMap<u64, ObjectRef>) -> Option<(&'static str, Value)> {
        match self.packet.kind {
            StackKind::Spell => self.spell(),
            StackKind::TriggeredAbility { .. } => self.triggered(),
            StackKind::ActivatedAbility { ability } if self.name == "Bubbling Cauldron" => {
                let paid = payments
                    .remove(&self.packet.id)
                    .expect("Cauldron sacrifice");
                let seat = self.packet.controller.index();
                let old = self.before.players[seat].life;
                let new = self.after.players[seat].life;
                assert_eq!(new, old + 4);
                let foe = self.packet.controller.other().index();
                let drained = self.before.players[foe].life - self.after.players[foe].life;
                assert_eq!(drained, if ability == 1 { 4 } else { 0 });
                Some((
                    CAULDRON,
                    json!({"ability":ability, "sacrifice":paid, "life":[old,new], "drained":drained}),
                ))
            }
            _ => None,
        }
    }
}

#[derive(Default)]
struct CoreSet {
    seen: BTreeSet<&'static str>,
    cauldron_payments: BTreeMap<u64, ObjectRef>,
    receipts: Vec<Value>,
    mulligans: [u8; 2],
}

impl CoreSet {
    // A Newt death trigger can resolve between payment and life gain.
    // Keep the exact sacrifice tied to the activated ability on the stack.
    fn record_payment(&mut self, before: &Observation, after: &Observation) {
        for packet in &after.stack {
            let StackKind::ActivatedAbility { ability } = packet.kind else {
                continue;
            };
            if packet.is_copy
                || before.stack.iter().any(|item| item.id == packet.id)
                || !packet
                    .source_identity()
                    .is_some_and(|(_, card)| card.name() == "Bubbling Cauldron")
            {
                continue;
            }
            let seat = packet.controller.index();
            assert_eq!(
                after.players[seat].permanents_sacrificed_this_turn,
                before.players[seat].permanents_sacrificed_this_turn + 1
            );
            let mut gone = creatures(before, packet.controller)
                .filter(|o| exact(after, o.reference).is_none());
            let paid = gone.next().expect("creature left as a cost");
            assert!(gone.next().is_none());
            if ability == 1 {
                assert_eq!(paid.name, "Festering Newt");
            }
            assert!(
                self.cauldron_payments
                    .insert(packet.id, paid.reference)
                    .is_none()
            );
        }
    }

    fn note(
        &mut self,
        coverage: &mut Coverage,
        event: &'static str,
        before: &Observation,
        details: Value,
    ) {
        if self.seen.insert(event) {
            coverage.note(event);
            self.receipts
                .push(json!({"event":event,"turn":before.turn,"step":before.step,
            "revision":before.revision,"viewer":before.viewer,"details":details}));
        }
    }

    // Creation precedes the optional attachment choice. By the time this
    // trigger leaves the stack the Cat is already on the battlefield.
    fn entering_aura(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
    ) {
        let Some(choice) = &after.effect_choice else {
            return;
        };
        let EffectChoiceKind::EnteringAuraRecipient { aura } = choice.kind else {
            return;
        };
        let packet = after.resolving.as_ref().unwrap();
        let (source, card) = packet.source_identity().unwrap();
        assert_eq!(card.name(), "Ajani's Chosen");
        assert_eq!(packet.entering_object, Some(aura));
        assert!(choice.optional);
        assert_eq!(choice.candidates.len(), 1);
        let cat = choice.candidates[0];
        let row = exact(after, cat).unwrap();
        let aura_row = exact(after, aura).unwrap();
        assert!(aura_row.has_subtype("Aura") && aura_row.attached_to.is_some());
        assert!(row.is_token() && row.has_subtype("Cat") && row.entered_this_turn);
        assert_eq!(row.controller, packet.controller);
        assert!(exact(before, cat).is_none());
        self.note(
            coverage,
            CAT,
            before,
            json!({"source":source,"trigger":packet.id,"aura":aura,"cat":cat}),
        );
    }

    fn granted_mana(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        let Action::TapGrantedMana {
            card,
            grantor,
            production,
        } = *action
        else {
            return;
        };
        let source = exact(before, grantor).unwrap();
        assert_eq!(source.name, "Manaweft Sliver");
        let old = object(before, card).unwrap();
        let new = exact(after, old.reference).unwrap();
        assert_eq!(source.controller, old.controller);
        assert!(old.is_creature() && old.has_subtype("Sliver") && !old.tapped && new.tapped);
        let seat = old.controller.index();
        assert_eq!(production[..5].iter().sum::<u32>(), 1);
        assert_eq!(production[5], 0);
        for (slot, amount) in production.iter().enumerate() {
            assert_eq!(
                after.players[seat].mana[slot],
                before.players[seat].mana[slot] + amount
            );
        }
        self.note(
            coverage,
            MANA,
            before,
            json!({"sliver":old.reference,"grantor":grantor,"mana":production}),
        );
    }
}

impl Mechanics for CoreSet {
    fn preferred_action(&self, view: &Observation, actions: &[Action]) -> Option<usize> {
        let player = view.viewer;
        let hand = || {
            view.objects
                .iter()
                .filter(|o| o.zone == Zone::Hand && o.owner == player)
        };
        if let Some(i) = actions.iter().position(|a| *a == Action::Mulligan) {
            let used = self.mulligans[player.index()];
            let lands = hand().filter(|o| o.card.is_land()).count();
            return ((used < 2 && lands < 2) || (used < 4 && lands == 0)).then_some(i);
        }
        if actions.iter().any(|a| matches!(a, Action::Bottom { .. })) {
            return actions
                .iter()
                .enumerate()
                .filter_map(|(i, a)| {
                    let Action::Bottom { card } = *a else {
                        return None;
                    };
                    let row = object(view, card)?;
                    (!row.card.is_land()).then_some((row.card.fixed_mana_value(), i))
                })
                .max()
                .map(|(_, i)| i);
        }
        if actions.iter().any(|a| matches!(a, Action::PlayLand { .. })) {
            return None;
        }
        let main = view.active == player
            && matches!(view.step, Step::Main1 | Step::Main2)
            && view.stack.is_empty()
            && view.announcing.is_none();
        let own = || creatures(view, player);
        let score = |action: &Action| -> Option<u8> {
            let id = match *action {
                Action::ChooseTarget {
                    target: Target::Player(target),
                } => {
                    let item = view.announcing.as_ref()?;
                    if item
                        .attachment_trigger
                        .as_ref()
                        .is_some_and(|g| g.granting_card.name() == "Thorncaster Sliver")
                    {
                        return (target != player).then_some(99);
                    }
                    let name = item.source_identity()?.1.name();
                    return (target
                        == if name == "Congregate" {
                            player
                        } else {
                            player.other()
                        })
                    .then_some(80);
                }
                Action::ChooseTarget {
                    target: Target::Card(id),
                } => {
                    let row = object(view, id)?;
                    let item = view.announcing.as_ref()?;
                    let spell = item.source_identity()?.1;
                    let friendly = matches!(
                        spell.name(),
                        "Giant Growth" | "Divine Favor" | "Trained Condor"
                    );
                    return ((row.controller == player) == friendly).then_some(if row.is_token() {
                        60
                    } else {
                        75
                    });
                }
                Action::AnnounceActivate { card, .. } | Action::Activate { card, .. } if main => {
                    let source = object(view, card)?;
                    match source.name {
                        "Bubbling Cauldron"
                            if !self.seen.contains(CAULDRON) && own().next().is_some() =>
                        {
                            return Some(86);
                        }
                        "Soulmender" if own().any(|o| o.name == "Archangel of Thune") => {
                            return Some(92);
                        }
                        _ => return None,
                    }
                }
                Action::AnnounceCast { card }
                | Action::BeginCast { card, .. }
                | Action::Cast {
                    card, target: None, ..
                } if main => card,
                _ => return None,
            };
            let row = object(view, id)?;
            match row.name {
                "Kalonian Hydra" | "Thorncaster Sliver" | "Archangel of Thune"
                | "Ajani's Chosen" => Some(96),
                "Sporemound" | "Young Pyromancer" | "Manaweft Sliver" => Some(95),
                "Banisher Priest" | "Doom Blade"
                    if creatures(view, player.other()).next().is_some() =>
                {
                    Some(93)
                }
                "Hive Stirrings" | "Molten Birth" | "Divination" | "Bubbling Cauldron" => Some(90),
                "Predatory Sliver" | "Megantic Sliver" => Some(89),
                "Divine Favor" | "Pacifism" | "Claustrophobia" | "Sensory Deprivation"
                    if own().any(|o| o.name == "Ajani's Chosen") =>
                {
                    Some(88)
                }
                "Festering Newt" | "Soulmender" | "Elvish Mystic" => Some(70),
                _ => None,
            }
        };
        actions
            .iter()
            .enumerate()
            .filter_map(|(i, a)| score(a).map(|s| (s, i)))
            .max()
            .map(|(_, i)| i)
    }

    fn record(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        if *action == Action::Mulligan {
            self.mulligans[before.viewer.index()] += 1;
        }
        if let Some(outcome) = after.outcome {
            assert!(after.actor.is_none() && after.actions.is_empty());
            // Check the actual terminal reason for this fixed schedule.
            let lost = |player: Player| after.players[player.index()].life <= 0;
            match outcome {
                Outcome::Winner(winner) => {
                    assert!(!lost(winner));
                    assert!(
                        lost(winner.other()),
                        "unexpected finish at {:?} on turn {} after {action:?}",
                        after.step,
                        after.turn
                    );
                }
                Outcome::Draw => assert!(lost(Player::P0) && lost(Player::P1)),
            }
        }
        self.record_payment(before, after);
        self.entering_aura(coverage, before, after);
        self.granted_mana(coverage, before, after, action);
        if let Some(result) = Resolution::completed(before, after, action)
            && let Some((event, details)) = result.outcome(&mut self.cauldron_payments)
        {
            self.note(
                coverage,
                event,
                before,
                json!({"source":result.source,"name":result.name,
            "packet":result.packet.id,"result":details}),
            );
        }
    }

    fn receipts(&self) -> Option<&[Value]> {
        Some(&self.receipts)
    }
}

#[test]
fn magic_2014_complete_games_exercise_its_mechanics() {
    let allowed = members(SET, MEMBERS);
    let workload: Workload = serde_json::from_str(DECKS).unwrap();
    assert_eq!(workload.pairings.len(), 8);
    let mut coverage = WorkloadCoverage::default();
    let mut decks = BTreeSet::new();
    for (index, pair) in workload.pairings.iter().enumerate() {
        decks.extend([&pair.p0, &pair.p1]);
        assert_ne!(pair.p0, pair.p1);
        let starts: BTreeSet<_> = pair
            .runs
            .iter()
            .map(|run| (run.starting_player, run.swap_decks))
            .collect();
        assert_eq!(starts.len(), 4);
        run_pair::<CoreSet>("m14", &workload, &allowed, index, &mut coverage);
    }
    assert_eq!(decks.len(), 8);
    assert_eq!(coverage.games, 32);
    assert_eq!(coverage.cast_colors, colors::ALL);
    assert!(coverage.private_branches > 0);
    for event in [
        HIVE, BOOST, THORNS, MANA, PRIEST, THUNE, HYDRA, CAT, BIRTH, PYROMANCER, DOOM, DRAW,
        CAULDRON, SPORES,
    ] {
        assert!(
            coverage.events.contains_key(event),
            "missing {event}: {:?}",
            coverage.events
        );
    }
}

#[test]
fn every_magic_2014_identity_is_supported() {
    let cards = members(SET, MEMBERS);
    assert_eq!(cards.values().collect::<BTreeSet<_>>().len(), MEMBERS);
    for (name, oracle) in cards {
        let card = Card::from_name(&name).unwrap_or_else(|| panic!("missing {name}"));
        assert!(card.is_supported(), "gated {name}");
        assert_eq!(card.info().oracle_id, Some(oracle.as_str()), "{name}");
    }
}
