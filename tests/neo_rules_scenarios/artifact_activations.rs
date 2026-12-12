//! Artifact activation history, including mana abilities and an outer cost already locked.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const REDUCER: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        first_layer: AbilityLayer::Rule,
        line: 0,
        fragments: &[StaticAbilityFragment::ControlledActivationReduction {
            kinds: 16,
            amount: ActivationReductionAmount::FirstArtifactActivation(2),
            leave_one_mana: false,
        }],
    }],
    ..CardRules::EMPTY
};
const WHITE: Mana = [1, 0, 0, 0, 0, 0];
const RED: Mana = [0, 0, 0, 1, 0, 0];
const fn ability(cost: ActivationCost, program: &'static [Instruction]) -> ActivatedAbility {
    ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cycling: false,
        exhaust: false,
        sorcery: false,
        once_per_turn: false,
        cost,
        targets: TargetPlan::NONE,
        program,
    }
}
const PAY: ActivationCost = ActivationCost {
    mana_component: true,
    generic: 2,
    ..ActivationCost::ZERO
};
const PAY_TAP: ActivationCost = ActivationCost { tap: true, ..PAY };
const MACHINE: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ability(PAY, &[Instruction::GainLife(PlayerSet::Controller, 1)]),
        ability(
            ActivationCost {
                colored: WHITE,
                ..PAY
            },
            &[Instruction::GainLife(PlayerSet::Controller, 1)],
        ),
        ActivatedAbility {
            origin: ActivationOrigin::Hand,
            ..ability(
                ActivationCost {
                    discard: true,
                    ..ActivationCost::ZERO
                },
                &[Instruction::GainLife(PlayerSet::Controller, 1)],
            )
        },
    ],
    ..CardRules::EMPTY
};
const WHITE_MANA: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ability(
        PAY_TAP,
        &[Instruction::AddMana(ManaProduction::Fixed(WHITE))],
    )],
    ..CardRules::EMPTY
};
const RED_MANA: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ability(
        PAY_TAP,
        &[Instruction::AddMana(ManaProduction::Fixed(RED))],
    )],
    ..CardRules::EMPTY
};
const SAC_MANA: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ability(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        &[Instruction::AddMana(ManaProduction::Fixed(WHITE))],
    )],
    ..CardRules::EMPTY
};
fn fixture() -> fixture_rules::Guard {
    fixture_rules::activate(&[
        (Card::from_name("Doubling Season").unwrap(), &REDUCER),
        (Card::from_name("Short Bow").unwrap(), &MACHINE),
        (Card::from_name("Candy Trail").unwrap(), &WHITE_MANA),
        (Card::from_name("Goldvein Pick").unwrap(), &RED_MANA),
        (Card::from_name("Mazemind Tome").unwrap(), &SAC_MANA),
    ])
}
fn announce(id: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card: id,
        ability,
        counter_payment: Counters::default(),
    }
}
fn pay_if_needed(g: &mut Game) {
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g)
    }
}
fn mana_action(g: &Game, source: CardId) -> Action {
    g.legal_actions()
        .into_iter()
        .find(|action| matches!(action,Action::ActivateMana{card,..} if *card==source))
        .expect("eligible mana activation")
}

#[test]
fn only_artifact_permanents_count_and_the_history_predates_the_cost_reducer() {
    let _rules = fixture();
    let p = Player::P0;
    let mut g = scenario(p);
    g.state.players[p.index()].mana = [0; 6];
    let source = put(&mut g, p, "Short Bow", Zone::Battlefield);
    let in_hand = put(&mut g, p, "Short Bow", Zone::Hand);
    act(&mut g, announce(in_hand, 2));
    pay_if_needed(&mut g);
    settle(&mut g);
    assert!(
        !g.state.players[p.index()]
            .turn_facts
            .artifact_activated_this_turn
    );
    let producer = put(&mut g, p, "Mazemind Tome", Zone::Battlefield);
    let before = g.snapshot();
    let action = mana_action(&g, producer);
    let revision = g.revision();
    let index = g.legal_actions().iter().position(|a| *a == action).unwrap();
    let mut sibling = g.clone();
    sibling.apply_index(p, revision, index).unwrap();
    act(&mut g, action.clone());
    assert_eq!(g.snapshot(), sibling.snapshot());
    assert_eq!(g.object_view(producer).zone, Zone::Graveyard);
    assert!(
        g.state.players[p.index()]
            .turn_facts
            .artifact_activated_this_turn
    );
    assert!(
        !g.state.players[p.other().index()]
            .turn_facts
            .artifact_activated_this_turn
    );
    put(&mut g, p, "Doubling Season", Zone::Battlefield);
    reject(&mut g, announce(source, 0));
    sibling.restore(&before).unwrap();
    assert_eq!(
        sibling.apply_index(p, revision, index),
        Err(Error::StaleRevision)
    );
    put(&mut sibling, p, "Doubling Season", Zone::Battlefield);
    act(&mut sibling, announce(source, 0));
    pay_if_needed(&mut sibling);
    settle(&mut sibling);
    assert!(
        sibling.state.players[p.index()]
            .turn_facts
            .artifact_activated_this_turn
    );
    reject(&mut sibling, announce(source, 0));
}

#[test]
fn mana_window_locks_outer_discount_and_projected_producers_only_get_one_first_activation() {
    let _rules = fixture();
    let p = Player::P0;
    let mut g = scenario(p);
    g.state.players[p.index()].mana = [0; 6];
    put(&mut g, p, "Doubling Season", Zone::Battlefield);
    let source = put(&mut g, p, "Short Bow", Zone::Battlefield);
    let white = put(&mut g, p, "Candy Trail", Zone::Battlefield);
    put(&mut g, p, "Goldvein Pick", Zone::Battlefield);
    let spell = put(&mut g, p, "Lightning Helix", Zone::Hand);
    reject(&mut g, Action::AnnounceCast { card: spell });
    let mut spell_branch = g.clone();
    spell_branch.state.players[p.index()].mana = [0, 0, 0, 0, 0, 2];
    act(&mut spell_branch, Action::AnnounceCast { card: spell });
    // The outer activation reserves the first-use reduction before its mana window.
    // The inner producer therefore still costs two, even though it finishes first.
    reject(&mut g, announce(source, 1));
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 2];
    act(&mut g, announce(source, 1));
    let action = mana_action(&g, white);
    act(&mut g, action);
    assert!(
        g.state.players[p.index()]
            .turn_facts
            .artifact_activated_this_turn
    );
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 21);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    reject(&mut g, announce(source, 0));
}
