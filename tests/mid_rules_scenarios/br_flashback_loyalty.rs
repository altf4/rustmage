use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const FIRE: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[Instruction::DamageScaled(AmountValue::ChosenX)],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        flashback_cost: Some(ManaCost {
            colored: [0, 0, 0, 1, 0, 0],
            generic: 3,
        }),
        flashback_additional: Some(AdditionalCost {
            kind: EffectChoiceKind::RemoveChosenXPermanentCounters {
                amount: None,
                kind: CounterKind::Loyalty,
                bearer_kinds: 64,
            },
            filter: SacrificeFilter {
                kinds: 64,
                keywords: Keywords::NONE,
                source_only: false,
                nonland: false,
                other: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: None,
            },
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
fn remove(g: &Game, id: CardId) -> Action {
    Action::ChooseCreatureCounterCost {
        object: g.object_ref(id),
        counter: CounterKind::Loyalty,
    }
}
#[test]
fn flashback_pays_positive_x_from_any_number_of_owned_walkers_and_pays_the_fixed_mana_component_only()
 {
    let p = Player::P1;
    let fire = Card::from_name("Shock").unwrap();
    let _rules = fixture_rules::activate(&[(fire, &FIRE)]);
    let mut g = scenario(p);
    let id = spawn(&mut g, p, fire, Zone::Graveyard);
    g.state.players[p.index()].mana = [0, 0, 0, 1, 0, 3];
    let initial = Action::AnnounceFlashback { card: id };
    let opposing = put(&mut g, p.other(), "Chandra, Flameshaper", Zone::Battlefield);
    g.add_counter(opposing, CounterKind::Loyalty, 7);
    let creature = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    g.add_counter(creature, CounterKind::Loyalty, 5);
    assert!(!g.legal_actions().contains(&initial));
    let a = put(&mut g, p, "Ajani, Caller of the Pride", Zone::Battlefield);
    let b = put(&mut g, p, "Liliana of the Veil", Zone::Battlefield);
    g.add_counter(a, CounterKind::Loyalty, 2);
    g.add_counter(b, CounterKind::Loyalty, 3);
    let ca = g.counter_count(a, CounterKind::Loyalty);
    let cb = g.counter_count(b, CounterKind::Loyalty);
    let mut poor = g.clone();
    poor.state.players[p.index()].mana = [0; 6];
    assert!(!poor.legal_actions().contains(&initial));
    act(&mut g, initial);
    let domain = g.x_choice().expect("choose X");
    assert!(!domain.contains(0));
    assert!(domain.contains((ca + cb) as u32));
    assert!(!domain.contains((ca + cb + 1) as u32));
    reject(&mut g, Action::ChooseX { value: 0 });
    act(&mut g, Action::ChooseX { value: 3 });
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    let wrong = remove(&g, opposing);
    reject(&mut g, wrong);
    let wrong = remove(&g, creature);
    reject(&mut g, wrong);
    let first = remove(&g, a);
    act(&mut g, first);
    let saved = g.snapshot();
    let choice = remove(&g, b);
    let index = g
        .legal_actions()
        .iter()
        .position(|candidate| candidate == &choice)
        .unwrap();
    let mut indexed = g.clone();
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    act(&mut g, choice.clone());
    assert_eq!(g.snapshot(), indexed.snapshot());
    g.restore(&saved).unwrap();
    act(&mut g, choice.clone());
    act(&mut g, choice);
    pay(&mut g);
    let spell = g.state.stack.last().unwrap();
    assert_eq!(spell.x, Some(3));
    assert_eq!(spell.mana_value(), 4);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    assert_eq!(
        (
            g.counter_count(a, CounterKind::Loyalty),
            g.counter_count(b, CounterKind::Loyalty)
        ),
        (ca - 1, cb - 2)
    );
    settle(&mut g);
    assert_eq!(
        (
            g.object_view(id).zone,
            g.state.players[p.other().index()].life
        ),
        (Zone::Exile, 17)
    );
}
#[test]
fn hand_cast_keeps_ordinary_mana_x_and_flashback_counter_domain_handles_wide_stacks() {
    let p = Player::P0;
    let card = Card::from_name("Shock").unwrap();
    let _rules = fixture_rules::activate(&[(card, &FIRE)]);
    let mut g = scenario(p);
    let spell = spawn(&mut g, p, card, Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    assert!(g.x_choice().unwrap().contains(0));
    act(&mut g, Action::ChooseX { value: 0 });
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(g.state.players[p.other().index()].life, 20);
    let a = put(&mut g, p, "Liliana of the Veil", Zone::Battlefield);
    g.add_counter(a, CounterKind::Loyalty, 100_000);
    act(&mut g, Action::AnnounceFlashback { card: spell });
    assert!(g.x_choice().unwrap().contains(100_000));
}
