//! Complete Magic 2015 games using the common replay and branch checks.
use rustmage::*;
use rustmage_core::cards::{ARTIFACT_KIND, CREATURE_KIND, colors};
use serde_json::{Value, json};
use std::collections::BTreeSet;

#[path = "support/complete_games.rs"]
mod complete_games;
use complete_games::*;

const SET: &str = include_str!("../data/sets/m15.json");
const DECKS: &str = include_str!("../data/decks/m15-set.json");
const MEMBERS: usize = 269;

const CONVOKE: &str = "Creatures tapped to pay part of a printed convoke cost";
const ENGINEER: &str = "Chief Engineer let creatures pay for a nonconvoke artifact";
const PARAGON: &str = "A Paragon entering increased another creature of its color by +1/+1";
const SQUID: &str = "Coral Barrier created a blue Squid token";
const SKULKER: &str = "A card draw trigger placed a counter on Chasm Skulker";
const SCUDDER: &str = "Necrogen Scudder cost its controller three life on entry";
const RABBLE: &str = "Goblin Rabblemaster created a hasty Goblin before attackers";
const INSECTS: &str = "Hornets created flying deathtouch Insects";
const SLIVER: &str = "Leeching Sliver drained the defending player before combat damage";
const ELF: &str = "Sunblade Elf entered as a 2/2 while its controller had a Plains";
const EVENTS: [&str; 10] = [
    CONVOKE, ENGINEER, PARAGON, SQUID, SKULKER, SCUDDER, RABBLE, INSECTS, SLIVER, ELF,
];

fn object(view: &Observation, id: CardId) -> Option<&ObjectView> {
    view.objects.iter().find(|v| v.id == id)
}
fn exact(view: &Observation, r: ObjectRef) -> Option<&ObjectView> {
    object(view, r.card).filter(|v| v.reference == r)
}
fn controlled(view: &Observation, p: Player) -> impl Iterator<Item = &ObjectView> {
    view.objects
        .iter()
        .filter(move |v| v.zone == Zone::Battlefield && v.controller == p)
}
fn engineer(view: &Observation, p: Player) -> Option<ObjectRef> {
    controlled(view, p)
        .find(|v| v.name == "Chief Engineer")
        .map(|v| v.reference)
}
fn newly_created<'a>(
    before: &Observation,
    after: &'a Observation,
    p: Player,
    kind: &str,
) -> Vec<&'a ObjectView> {
    controlled(after, p)
        .filter(|v| {
            v.token.is_some() && v.has_subtype(kind) && exact(before, v.reference).is_none()
        })
        .collect()
}

#[derive(Default)]
struct Magic2015 {
    receipts: Vec<Value>,
    seen: BTreeSet<&'static str>,
    proposed: BTreeSet<(u32, ObjectRef)>,
}

impl Magic2015 {
    fn note(
        &mut self,
        coverage: &mut Coverage,
        event: &'static str,
        view: &Observation,
        details: Value,
    ) {
        if self.seen.insert(event) {
            coverage.note(event);
            self.receipts.push(json!({"event":event,"turn":view.turn,"step":view.step,"revision":view.revision,"viewer":view.viewer,"details":details}));
        }
    }
    fn payment(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        payment: Mana,
    ) {
        let Some(choice) = before
            .convoke_choice
            .as_ref()
            .filter(|c| !c.selected.is_empty())
        else {
            return;
        };
        let Some(item) = after.stack.iter().find(|s| {
            s.kind == StackKind::Spell
                && !s.is_copy
                && s.source_identity().is_some_and(|(o, _)| o == choice.spell)
        }) else {
            return;
        };
        let (_, card) = item.source_identity().unwrap();
        let cast = item.cast.unwrap();
        assert_eq!(cast.payment, payment);
        let (colored, generic) = card.cost();
        let expected = colored.iter().sum::<u32>() + generic;
        let mut paid = payment;
        let mut contributors = BTreeSet::new();
        for c in &choice.selected {
            let old = exact(before, c.object).unwrap();
            let new = exact(after, c.object).unwrap();
            assert_eq!(old.zone, Zone::Battlefield);
            assert_eq!(old.controller, cast.caster);
            assert_ne!(old.kinds & CREATURE_KIND, 0);
            assert!(contributors.insert(c.object));
            assert!(!old.tapped && new.tapped);
            let color = match c.contribution {
                ConvokeContribution::White => Some((0, colors::WHITE)),
                ConvokeContribution::Blue => Some((1, colors::BLUE)),
                ConvokeContribution::Black => Some((2, colors::BLACK)),
                ConvokeContribution::Red => Some((3, colors::RED)),
                ConvokeContribution::Green => Some((4, colors::GREEN)),
                ConvokeContribution::Generic => None,
            };
            if let Some((i, mask)) = color {
                assert_ne!(old.colors & mask, 0);
                paid[i] += 1;
            }
        }
        assert_eq!(
            payment.iter().sum::<u32>() + u32::try_from(contributors.len()).unwrap(),
            expected
        );
        assert!(paid.into_iter().zip(colored).all(|(p, c)| p >= c));
        let provider = engineer(before, cast.caster);
        let event = if card.has_convoke() {
            CONVOKE
        } else {
            assert_ne!(card.kind_mask() & ARTIFACT_KIND, 0);
            assert!(provider.is_some());
            ENGINEER
        };
        self.note(coverage,event,before,json!({"spell":card.name(),"id":item.id,"caster":cast.caster,"engineer":provider,"paid":payment,"convoked":choice.selected}));
    }
}

fn resolved<'a>(
    before: &'a Observation,
    after: &Observation,
    action: &Action,
) -> Option<&'a SpellView> {
    let packet = before.resolving.as_ref().or_else(|| {
        matches!(action, Action::Pass)
            .then(|| before.stack.last())
            .flatten()
    })?;
    if packet.is_copy
        || after.resolving.as_ref().is_some_and(|s| s.id == packet.id)
        || after.stack.iter().any(|s| s.id == packet.id)
    {
        return None;
    }
    Some(packet)
}

fn evidence(
    before: &Observation,
    after: &Observation,
    item: &SpellView,
) -> Option<(&'static str, Value)> {
    let (source, card) = item.source_identity()?;
    let name = card.name();
    let p = item.controller;
    if item.kind == StackKind::Spell {
        let entrant = object(after, source.card)
            .filter(|v| v.zone == Zone::Battlefield && v.reference != source)?;
        if name.starts_with("Paragon of ") {
            let mut improved = Vec::new();
            for old in controlled(before, p)
                .filter(|v| v.kinds & CREATURE_KIND != 0 && v.colors & entrant.colors != 0)
            {
                if let Some(new) = exact(after, old.reference) {
                    assert_eq!(
                        (new.power, new.toughness),
                        (old.power + 1, old.toughness + 1)
                    );
                    improved.push(old.reference);
                }
            }
            if !improved.is_empty() {
                return Some((
                    PARAGON,
                    json!({"paragon":entrant.reference,"improved":improved}),
                ));
            }
        }
        if name == "Sunblade Elf"
            && let Some(plains) = controlled(after, p).find(|v| v.has_subtype("Plains"))
        {
            let bonus = controlled(after, p)
                .filter(|v| v.name == "Paragon of Eternal Wilds")
                .count() as i128;
            assert_eq!((entrant.power, entrant.toughness), (2 + bonus, 2 + bonus));
            return Some((
                ELF,
                json!({"plains":plains.reference,"power":entrant.power,"paragons":bonus}),
            ));
        }
        return None;
    }
    if !matches!(item.kind, StackKind::TriggeredAbility { .. }) {
        return None;
    }
    let loss =
        |player: Player| before.players[player.index()].life - after.players[player.index()].life;
    match name {
        "Chasm Skulker" => {
            let old = exact(before, source)?;
            let new = exact(after, source)?;
            assert_eq!(new.counters.plus_one, old.counters.plus_one + 1);
            assert_eq!(
                (new.power, new.toughness),
                (old.power + 1, old.toughness + 1)
            );
            Some((
                SKULKER,
                json!({"before":old.counters.plus_one,"after":new.counters.plus_one}),
            ))
        }
        "Coral Barrier" => {
            let created = newly_created(before, after, p, "Squid");
            assert_eq!(created.len(), 1);
            assert_eq!(created[0].colors, colors::BLUE);
            assert_eq!(
                created[0].card,
                Card::from_name("@token/pauper-squid").unwrap()
            );
            Some((
                SQUID,
                json!({"squid":created[0].reference,"power":created[0].power}),
            ))
        }
        "Necrogen Scudder" => {
            assert_eq!(loss(p), 3);
            Some((SCUDDER, json!({"controller":p,"lost":loss(p)})))
        }
        "Goblin Rabblemaster" => {
            let created = newly_created(before, after, p, "Goblin");
            if created.is_empty() {
                return None;
            }
            assert_eq!(before.step, Step::BeginCombat);
            assert_eq!(created.len(), 1);
            assert!(created[0].keywords.contains(Keywords::HASTE));
            Some((RABBLE, json!({"goblin":created[0].reference,"haste":true})))
        }
        "Hornet Queen" | "Hornet Nest" => {
            let created = newly_created(before, after, p, "Insect");
            let expected = if name == "Hornet Queen" {
                4
            } else {
                let damage = item.damage_received.as_ref().expect("Hornet Nest damage");
                assert_eq!(damage.recipient, source);
                usize::try_from(damage.amount).unwrap()
            };
            assert!(expected > 0);
            assert_eq!(created.len(), expected);
            let mut swarm = Vec::new();
            for insect in created {
                assert_eq!(insect.colors, colors::GREEN);
                assert!(
                    insect
                        .keywords
                        .contains(Keywords::FLYING | Keywords::DEATHTOUCH)
                );
                swarm.push(insect.reference);
            }
            Some((INSECTS, json!({"count":expected,"insects":swarm})))
        }
        "Leeching Sliver" => {
            assert_eq!(before.step, Step::Attackers);
            let foe = p.other();
            assert_eq!(loss(foe), 1);
            assert!(before.attackers.iter().any(|&id| {
                object(before, id).is_some_and(|v| v.controller == p && v.has_subtype("Sliver"))
            }));
            Some((
                SLIVER,
                json!({"defender":foe,"lost":loss(foe),"attackers":before.attackers}),
            ))
        }
        _ => None,
    }
}

impl Mechanics for Magic2015 {
    fn preferred_action(&self, view: &Observation, actions: &[Action]) -> Option<usize> {
        if let Some(i) = actions
            .iter()
            .position(|a| matches!(a, Action::BeginConvoke | Action::ChooseConvoker { .. }))
        {
            return Some(i);
        }
        if actions.iter().any(|a| matches!(a, Action::PlayLand { .. })) {
            return None;
        }
        // Use the staged announcement for an affordable convoke spell, even
        // when a mana-only shortcut would also be legal.
        let p = view.viewer;
        let provider = engineer(view, p);
        if controlled(view, p).any(|v| v.kinds & CREATURE_KIND != 0 && !v.tapped) {
            return actions.iter().position(|a|matches!(a,Action::AnnounceCast{card}
               if object(view,*card).is_some_and(|v|!self.proposed.contains(&(view.turn,v.reference)) &&
                 (v.card.has_convoke()||(provider.is_some()&&v.kinds&ARTIFACT_KIND!=0)))));
        }
        None
    }

    fn record(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        if let Action::AnnounceCast { card } = *action
            && let Some(v) = object(before, card)
        {
            self.proposed.insert((before.turn, v.reference));
        }
        if let Action::PayCosts { payment } = *action {
            self.payment(coverage, before, after, payment);
        }
        if let Some(packet) = resolved(before, after, action)
            && let Some((key, details)) = evidence(before, after, packet)
        {
            let (source, card) = packet.source_identity().unwrap();
            self.note(
                coverage,
                key,
                before,
                json!({"source":source,"name":card.name(),"packet":packet.id,"result":details}),
            );
        }
    }
    fn receipts(&self) -> Option<&[Value]> {
        Some(&self.receipts)
    }
}

#[test]
fn magic_2015_complete_games_exercise_its_mechanics() {
    let allowed = members(SET, MEMBERS);
    let workload: Workload = serde_json::from_str(DECKS).unwrap();
    let mut coverage = WorkloadCoverage::default();
    let mut decks = BTreeSet::new();
    assert_eq!(workload.pairings.len(), 8);
    for (index, pair) in workload.pairings.iter().enumerate() {
        assert_ne!(pair.p0, pair.p1);
        decks.extend([&pair.p0, &pair.p1]);
        let starts: BTreeSet<_> = pair
            .runs
            .iter()
            .map(|run| (run.starting_player, run.swap_decks))
            .collect();
        assert_eq!(starts.len(), 4);
        run_pair::<Magic2015>("m15", &workload, &allowed, index, &mut coverage);
    }
    assert_eq!(decks.len(), 8);
    assert_eq!(coverage.games, 32);
    assert_eq!(coverage.cast_colors, colors::ALL);
    assert!(coverage.private_branches > 0);
    for event in EVENTS {
        assert!(
            coverage.events.contains_key(event),
            "missing {event}: {:?}",
            coverage.events
        );
    }
}

#[test]
fn all_magic_2015_identities_are_supported() {
    let cards = members(SET, MEMBERS);
    assert_eq!(cards.values().collect::<BTreeSet<_>>().len(), MEMBERS);
    for (name, oracle) in cards {
        let card = Card::from_name(&name).unwrap_or_else(|| panic!("missing {name}"));
        assert!(card.is_supported(), "gated {name}");
        assert_eq!(card.info().oracle_id, Some(oracle.as_str()), "{name}");
    }
}
