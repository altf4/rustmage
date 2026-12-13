//! Controlled exile subsets and the exact return and attachment effects they create.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const PROTECTOR: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::ExileControlledUntilSourceLeaves {
                excluded_subtype: Some("Angel"),
            },
            players: PlayerSet::Controller,
            filter: SacrificeFilter {
                keywords: Keywords::NONE,
                source_only: false,
                kinds: 1,
                nonland: false,
                other: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: None,
            },
            amount: 0,
            optional_skip: None,
        }],
    }],
    ..CardRules::EMPTY
};
const PROTECTED: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::PROTECTION_EVERYTHING,
    ..CardRules::EMPTY
};
const CHANGELING: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::CHANGELING,
    ..CardRules::EMPTY
};

const STEAL: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::GainControlUntilEndTurn],
    ),
    ..CardRules::EMPTY
};
const BLINK: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::BlinkImmediately {
            counter: None,
            tapped: false,
        }],
    ),
    ..CardRules::EMPTY
};

fn reach(g: &mut Game, wanted: &Action) {
    for _ in 0..18 {
        if g.legal_actions().contains(wanted) {
            return;
        }
        assert_eq!(g.state.pending, Pending::Priority, "missing {wanted:?}");
        act(g, Action::Pass);
    }
    panic!("missing {wanted:?}");
}
fn select(g: &Game, id: CardId) -> Action {
    Action::ChooseEffectObject {
        object: g.object_ref(id),
    }
}

#[test]
fn chosen_nontargeted_subset_returns_together_to_owners_while_tokens_and_counters_stay_gone() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Serra Angel").unwrap(), &PROTECTOR),
        (Card::from_name("Grizzly Bears").unwrap(), &PROTECTED),
        (Card::from_name("Savannah Lions").unwrap(), &CHANGELING),
        (Card::from_name("Divination").unwrap(), &STEAL),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let protected = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let borrowed = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let opposing = put(&mut g, p.other(), "Llanowar Elves", Zone::Battlefield);
    let changeling = put(&mut g, p, "Savannah Lions", Zone::Battlefield);
    let take = put(&mut g, p, "Divination", Zone::Hand);
    cast(&mut g, take, Some(Target::Card(borrowed)));
    settle(&mut g);
    assert_eq!(g.object_view(borrowed).controller, p);
    g.add_counter(protected, CounterKind::PlusOne, 2);
    let generate = put(&mut g, p, "Dragon Fodder", Zone::Hand);
    cast(&mut g, generate, None);
    settle(&mut g);
    let tokens: Vec<_> = g
        .observe(p)
        .objects
        .iter()
        .filter(|o| o.zone == Zone::Battlefield && o.is_token())
        .map(|o| o.id)
        .collect();
    assert_eq!(tokens.len(), 2);
    let source = put(&mut g, p, "Serra Angel", Zone::Hand);
    cast(&mut g, source, None);
    reach(&mut g, &Action::FinishEffectChoice);
    for invalid in [source, opposing, changeling] {
        let choice = select(&g, invalid);
        reject(&mut g, choice);
    }
    let saved = g.snapshot();
    let mut none = g.clone();
    act(&mut none, Action::FinishEffectChoice);
    settle(&mut none);
    assert!(none.state.exile_links.is_empty());
    assert_eq!(none.object_view(protected).counters.plus_one, 2);
    let first = select(&g, protected);
    let index = g.legal_actions().iter().position(|a| a == &first).unwrap();
    none.restore(&saved).unwrap();
    none.apply_index(p, none.revision(), index).unwrap();
    act(&mut g, first);
    assert_eq!(g.snapshot(), none.snapshot());
    for id in [borrowed, tokens[0]] {
        let pick = select(&g, id);
        act(&mut g, pick);
    }
    assert_eq!(g.object_view(protected).zone, Zone::Battlefield);
    act(&mut g, Action::FinishEffectChoice);
    settle(&mut g);
    for id in [protected, borrowed] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
        assert!(
            g.state
                .exile_links
                .iter()
                .any(|l| l.exiled == g.object_ref(id) && l.source == g.object_ref(source))
        );
    }
    assert!(g.on_battlefield(tokens[1]));
    let bounce = put(&mut g, p, "Unsummon", Zone::Hand);
    cast(&mut g, bounce, Some(Target::Card(source)));
    settle(&mut g);
    assert_eq!(g.object_view(source).zone, Zone::Hand);
    assert_eq!(
        (
            g.object_view(protected).zone,
            g.object_view(protected).counters.plus_one
        ),
        (Zone::Battlefield, 0)
    );
    assert_eq!(
        (
            g.object_view(borrowed).zone,
            g.object_view(borrowed).controller
        ),
        (Zone::Battlefield, p.other())
    );
    assert!(g.state.exile_links.is_empty());
    assert_eq!(
        g.observe(p)
            .objects
            .iter()
            .filter(|o| o.zone == Zone::Battlefield && o.is_token())
            .count(),
        1
    );
}

#[test]
fn leaving_and_returning_before_the_entry_trigger_resolves_does_not_exile_anything() {
    let _scope = fixture_rules::activate(&[
        (Card::from_name("Serra Angel").unwrap(), &PROTECTOR),
        (Card::from_name("Unsummon").unwrap(), &BLINK),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let candidate = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let angel = put(&mut g, p, "Serra Angel", Zone::Hand);
    cast(&mut g, angel, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    let first = g.object_ref(angel);
    let flicker = put(&mut g, p, "Unsummon", Zone::Hand);
    cast(&mut g, flicker, Some(Target::Card(angel)));
    reach(&mut g, &Action::FinishEffectChoice);
    assert_ne!(g.object_ref(angel), first);
    // Decline the fresh incarnation's trigger. The first incarnation's trigger cannot exile.
    act(&mut g, Action::FinishEffectChoice);
    settle(&mut g);
    assert!(g.on_battlefield(candidate));
    assert!(g.state.exile_links.is_empty());
}
