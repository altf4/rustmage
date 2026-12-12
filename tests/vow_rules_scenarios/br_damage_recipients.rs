use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const BALLISTA: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Any)),
        &[
            Instruction::DamageRememberPermanents(1),
            Instruction::PreventDamagedCreaturesBlockingThisTurn,
        ],
    ),
    ..CardRules::EMPTY
};
const REDIRECT: ReplacementSpec = ReplacementSpec::RedirectControlledDamageToSource;
const INTERCEPT: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, REDIRECT)],
    }],
    extras: &CardExtras {
        replacement_effects: &[REDIRECT],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const ECHO: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PermanentDamaged {
            relation: CastRelation::You,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::DamagePlayersScaled(
            PlayerSet::Opponent,
            AmountValue::DamageReceivedAmount,
        )],
    }],
    ..CardRules::EMPTY
};
const TWO: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Any),
            TargetSpec::one(TargetRule::Any),
        ]),
        &[Instruction::DamageByGroup { first: 1, other: 2 }],
    ),
    ..CardRules::EMPTY
};

fn blocker_choices(game: &mut Game, attacker: CardId) -> Vec<Action> {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(game, Action::Attack { card: attacker });
    act(game, Action::FinishAttackers);
    act(game, Action::Pass);
    act(game, Action::Pass);
    game.legal_actions()
}

#[test]
fn only_the_creature_actually_dealt_damage_is_unable_to_block_after_redirection_or_prevention() {
    let _rules =
        fixture_rules::activate(&[(Card::Shock, &BALLISTA), (Card::HillGiant, &INTERCEPT)]);
    let p = Player::P1;
    let mut root = scenario(p);
    let attacker = put(&mut root, p, "Grizzly Bears", Zone::Battlefield);
    let original = put(&mut root, p.other(), "Bear Cub", Zone::Battlefield);
    let ping = put(&mut root, p, "Shock", Zone::Hand);
    for prevention in [false, true] {
        let mut game = root.clone();
        if prevention {
            game.add_counter(original, CounterKind::Shield, 1);
        }
        cast(&mut game, ping, Some(Target::Card(original)));
        settle(&mut game);
        assert_eq!(
            game.object_view(original).damage,
            if prevention { 0 } else { 1 }
        );
        let block = Action::Block {
            blocker: original,
            attacker,
        };
        assert_eq!(
            blocker_choices(&mut game, attacker).contains(&block),
            prevention
        );
    }
    let intercept = put(&mut root, p.other(), "Hill Giant", Zone::Battlefield);
    cast(&mut root, ping, Some(Target::Card(original)));
    settle(&mut root);
    assert_eq!(root.object_view(original).damage, 0);
    assert_eq!(root.object_view(intercept).damage, 1);
    let mut returned = root.clone();
    returned.move_object(intercept, Zone::Hand);
    returned.move_object(intercept, Zone::Battlefield);
    assert!(
        blocker_choices(&mut returned, attacker).contains(&Action::Block {
            blocker: intercept,
            attacker
        })
    );
    let choices = blocker_choices(&mut root, attacker);
    assert!(choices.contains(&Action::Block {
        blocker: original,
        attacker
    }));
    assert!(!choices.contains(&Action::Block {
        blocker: intercept,
        attacker
    }));
}

#[test]
fn simultaneous_creature_and_planeswalker_damage_each_produce_their_own_echo() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Bear Cub").unwrap(), &ECHO),
        (Card::Divination, &TWO),
    ]);
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let walker = put(&mut game, p, "Liliana of the Veil", Zone::Battlefield);
    game.add_counter(walker, CounterKind::Loyalty, 5);
    let spell = put(&mut game, p, "Divination", Zone::Hand);
    announce(
        &mut game,
        spell,
        &[Target::Card(source), Target::Card(walker)],
    );
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |a| matches!(a, Action::PutTrigger { .. }));
    }
    let mut amounts: Vec<_> = game
        .state
        .stack
        .iter()
        .map(|item| {
            let damaged = item.damage_received.as_ref().unwrap();
            (damaged.recipient.card, damaged.amount)
        })
        .collect();
    amounts.sort_unstable();
    assert_eq!(amounts, vec![(source, 1), (walker, 2)]);
    game.move_object(source, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.state.players[p.other().index()].life, 17);
}
