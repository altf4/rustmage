use rustmage as _;

#[path = "../support/mod.rs"]
mod support;
use rustmage_core::{cards::*, engine::*};
use support::*;

mod green_basics;

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn activation(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}
fn choose_target(g: &mut Game, target: Target) {
    act(g, Action::ChooseTarget { target });
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
}
fn enter(g: &mut Game, p: Player, name: &str) -> CardId {
    let source = put(g, p, name, Zone::Hand);
    cast(g, source, None);
    passes(g);
    source
}
fn creature_tokens(g: &Game, p: Player, definition: u16) -> Vec<ObjectView> {
    g.observe(p)
        .objects
        .into_iter()
        .filter(|o| {
            o.zone == Zone::Battlefield
                && o.controller == p
                && o.is_token()
                && o.card == Card::from_catalogue_id(definition)
        })
        .collect()
}

mod saga_cohorts;

fn snow_battle() -> (Card, fixture_rules::Guard) {
    // Exercise the type mask independently of which types have been
    // printed on snow cards so far.
    use rustmage_core::cards::authored::{CardExtras, CardRules};
    const SNOW_BATTLE: CardRules = CardRules {
        effect: Effect::Permanent,
        extras: &CardExtras {
            snow: true,
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let siege = Card::from_name("@fixture/siege-front").unwrap();
    let rules = fixture_rules::activate(&[(siege, &SNOW_BATTLE)]);
    (siege, rules)
}

fn chapter(g: &mut Game, saga: CardId) {
    let lore = g.counter_count(saga, CounterKind::Lore);
    g.begin_step(Step::Main1);
    assert_eq!(g.counter_count(saga, CounterKind::Lore), lore + 1);
    g.prepare_triggers();
}
fn effect_object(g: &Game, id: CardId) -> Action {
    Action::ChooseEffectObject {
        object: g.object_ref(id),
    }
}
fn reach(g: &mut Game, action: &Action) {
    for _ in 0..40 {
        if g.legal_actions().contains(action) {
            return;
        }
        choose(g, |a| matches!(a, Action::Pass | Action::PutTrigger { .. }));
    }
    panic!("missing {action:?} while {:?}", g.state.pending);
}
fn scry(g: &mut Game, p: Player, count: usize) {
    let cards = g.observe(p).library_choice.unwrap().remaining;
    assert_eq!(cards.len(), count);
    assert!(g.observe(p.other()).library_choice.is_none());
    for c in cards {
        act(
            g,
            Action::ArrangeLibrary {
                card: c.id,
                destination: LibraryDestination::Top,
            },
        );
    }
}

mod green_choices;

mod legends;

mod cohorts;

mod late_sagas;

mod planeswalkers_and_koma;

mod snow_legends;

mod tribal_snow_and_sagas;
