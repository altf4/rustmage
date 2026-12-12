//! Distinct targets determine a spell's locked generic price after declarations.
use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const GROUPS: &[StaticAbilityGroup] = &[
    StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SpellCostPerTarget {
            caster: CastRelation::You,
            change: -1,
        }],
    },
    StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SpellCostPerTarget {
            caster: CastRelation::Opponent,
            change: 1,
        }],
    },
];
const PROVIDER: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    static_groups: GROUPS,
    extras: &CardExtras {
        static_ability_groups: GROUPS,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const CREATURE: TargetSpec = TargetSpec::one(TargetRule::Creature);
const TWO_CLAUSES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[CREATURE, CREATURE]),
        &[Instruction::GainLife(PlayerSet::Controller, 1)],
    ),
    ..CardRules::EMPTY
};
const OPTIONAL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Creature,
            min: 0,
            max: usize::MAX,
        }),
        &[Instruction::GainLife(PlayerSet::Controller, 1)],
    ),
    ..CardRules::EMPTY
};
const SCALAR: CardRules = CardRules {
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..OPTIONAL
};
const COPY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Spell)),
        &[Instruction::CopyTargetSpell {
            group: 0,
            retarget: true,
            exceptions: CopyExceptions::NONE,
        }],
    ),
    ..CardRules::EMPTY
};
fn target(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(id),
    }
}

#[test]
fn distinct_targets_across_clauses_control_legality_and_the_locked_price() {
    let _rules = fixture_rules::activate(&[
        (Card::GoblinPiker, &PROVIDER),
        (Card::Divination, &TWO_CLAUSES),
    ]);
    for owns_provider in [true, false] {
        let p = Player::P1;
        let mut game = scenario(p);
        let provider = put(
            &mut game,
            if owns_provider { p } else { p.other() },
            "Goblin Piker",
            Zone::Battlefield,
        );
        let second = put(&mut game, p, "Bear Cub", Zone::Battlefield);
        let spell = put(&mut game, p, "Divination", Zone::Hand); // {2}{U}
        game.state.players[p.index()].mana = [0, 1, 0, 0, 0, if owns_provider { 0 } else { 3 }];
        act(&mut game, Action::AnnounceCast { card: spell });
        act(&mut game, target(provider));
        if owns_provider {
            reject(&mut game, target(provider)); // One unique target still costs {1}{U}.
            act(&mut game, target(second));
        } else {
            reject(&mut game, target(second)); // Two unique targets would cost {4}{U}.
            act(&mut game, target(provider));
        }
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        pay(&mut game);
        assert_eq!(game.state.players[p.index()].mana, [0; 6]);
        settle(&mut game);
        assert_eq!(game.state.players[p.index()].life, 21);
    }
}

#[test]
fn optional_targets_change_scalar_x_affordability_before_and_after_choice() {
    let _rules = fixture_rules::activate(&[(Card::GoblinPiker, &PROVIDER), (Card::Shock, &SCALAR)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let a = put(&mut game, p, "Goblin Piker", Zone::Battlefield);
    let b = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let spell = put(&mut game, p, "Shock", Zone::Hand); // {X}{R}
    game.state.players[p.index()].mana = [0, 0, 0, 1, 0, 0];
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(&mut game, Action::ChooseX { value: 3 });
    let mut zero = game.clone();
    act(&mut zero, Action::ChooseX { value: 0 });
    act(&mut zero, Action::FinishTargets);
    pay(&mut zero);
    act(&mut game, Action::ChooseX { value: 2 });
    reject(&mut game, Action::FinishTargets);
    act(&mut game, target(a));
    reject(&mut game, Action::FinishTargets);
    act(&mut game, target(b));
    act(&mut game, Action::FinishTargets);
    pay(&mut game);
    assert_eq!(game.state.stack.last().unwrap().x, Some(2));
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);
}

#[test]
fn copied_spells_can_change_targets_without_paying_a_new_price() {
    let _rules = fixture_rules::activate(&[
        (Card::GoblinPiker, &PROVIDER),
        (Card::Divination, &TWO_CLAUSES),
        (Card::Shock, &COPY),
    ]);
    let p = Player::P0;
    let mut game = scenario(p);
    let provider = put(&mut game, p.other(), "Goblin Piker", Zone::Battlefield);
    let other = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let spell = put(&mut game, p, "Divination", Zone::Hand);
    let copy = put(&mut game, p, "Shock", Zone::Hand);
    game.state.players[p.index()].mana = [0, 1, 0, 1, 0, 4];
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, target(provider));
    act(&mut game, target(provider));
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    act(
        &mut game,
        Action::PayCosts {
            payment: [0, 1, 0, 0, 0, 3],
        },
    );
    assert_eq!(game.state.players[p.index()].mana.iter().sum::<u32>(), 2);
    cast(&mut game, copy, Some(Target::Spell(spell)));
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(
        &mut game,
        Action::SetStackTarget {
            index: 1,
            target: Target::Card(other),
        },
    );
    act(&mut game, Action::FinishStackTargets);
    assert!(game.state.stack.last().unwrap().is_copy);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 22);
}

const X_CREATURES: TargetPlan = TargetPlan::Single(TargetSpec {
    rule: TargetRule::creature_you_control(),
    min: 0,
    max: usize::MAX,
});
const EXACT_SCALAR: CardRules = CardRules {
    effect: Effect::Spell(X_CREATURES, &[Instruction::TargetsExactlyX]),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const BOUNDED_SCALAR: CardRules = CardRules {
    effect: Effect::Spell(X_CREATURES, &[]),
    extras: &CardExtras {
        x_symbols: 1,
        targets_up_to_x: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn target_discounts_allow_positive_x_islands_and_stop_at_target_saturation() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::GoblinPiker, &PROVIDER),
        (opt, &EXACT_SCALAR),
        (Card::Shock, &BOUNDED_SCALAR),
    ]);
    for p in [Player::P0, Player::P1] {
        for optional in [false, true] {
            let mut game = scenario(p);
            let a = put(&mut game, p, "Goblin Piker", Zone::Battlefield);
            put(&mut game, p, "Goblin Piker", Zone::Battlefield);
            let spell = put(
                &mut game,
                p,
                if optional { "Shock" } else { "Opt" },
                Zone::Hand,
            );
            put(
                &mut game,
                p.other(),
                "Thalia, the Survivor",
                Zone::Battlefield,
            );
            game.state.players[p.index()].mana = [0; 6];
            game.state.players[p.index()].mana[if optional { 3 } else { 1 }] = 1;
            let begin = Action::AnnounceCast { card: spell };
            let index = game
                .legal_actions()
                .iter()
                .position(|legal| *legal == begin)
                .unwrap();
            let mut indexed = game.clone();
            indexed.apply_index(p, indexed.revision(), index).unwrap();
            act(&mut game, begin);
            assert_eq!(game.snapshot(), indexed.snapshot());
            let upper = if optional { 3 } else { 2 };
            assert_eq!(
                game.x_choice().unwrap().intervals,
                vec![XInterval {
                    minimum: 1,
                    maximum: upper
                }]
            );
            let legal = game.legal_actions();
            let values: Vec<_> = legal
                .iter()
                .filter_map(|a| match a {
                    Action::ChooseX { value } => Some(*value),
                    _ => None,
                })
                .collect();
            assert_eq!(values, (1..=upper).collect::<Vec<_>>());
            reject(&mut game, Action::ChooseX { value: 0 });
            reject(&mut game, Action::ChooseX { value: upper + 1 });
            let mut restored = game.clone();
            let checkpoint = game.snapshot();
            for value in values {
                restored.restore(&checkpoint).unwrap();
                let action = Action::ChooseX { value };
                let index = legal.iter().position(|legal| *legal == action).unwrap();
                let mut indexed = restored.clone();
                indexed.apply_index(p, indexed.revision(), index).unwrap();
                act(&mut restored, action);
                assert_eq!(restored.snapshot(), indexed.snapshot());
            }
            act(&mut game, Action::ChooseX { value: 1 });
            act(&mut game, target(a));
            if game.legal_actions().contains(&Action::FinishTargets) {
                act(&mut game, Action::FinishTargets);
            }
            pay(&mut game);
            assert_eq!(game.state.stack.last().unwrap().x, Some(1));
            assert_eq!(game.state.players[p.index()].mana, [0; 6]);
        }
    }
}

#[test]
fn adventures_use_their_spell_faces_target_discounts_and_commit_the_chosen_x() {
    let _rules = fixture_rules::activate(&[(Card::GoblinPiker, &PROVIDER)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let recipient = put(&mut game, player, "Goblin Piker", Zone::Battlefield);
    put(&mut game, player, "Goblin Piker", Zone::Battlefield);
    put(
        &mut game,
        player.other(),
        "Thalia, the Survivor",
        Zone::Battlefield,
    );
    let spell = put(
        &mut game,
        player,
        "Elusive Otter // Grove's Bounty",
        Zone::Hand,
    );
    game.state.players[player.index()].mana = [0, 0, 0, 0, 1, 0];
    let announce = Action::AnnounceAdventure { card: spell };
    let index = game
        .legal_actions()
        .iter()
        .position(|legal| *legal == announce)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(&mut game, announce);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(
        game.x_choice().unwrap().intervals,
        vec![XInterval {
            minimum: 1,
            maximum: 3
        }]
    );
    reject(&mut game, Action::ChooseX { value: 0 });
    let choose = Action::ChooseX { value: 1 };
    let index = game
        .legal_actions()
        .iter()
        .position(|legal| *legal == choose)
        .unwrap();
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(&mut game, choose);
    assert_eq!(game.snapshot(), indexed.snapshot());
    act(&mut game, target(recipient));
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    act(&mut game, Action::AllocateTargetAmount { amount: 1 });
    pay(&mut game);
    assert_eq!(game.state.stack.last().unwrap().x, Some(1));
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    settle(&mut game);
    assert_eq!(game.counter_count(recipient, CounterKind::PlusOne), 1);
    assert_eq!(game.object_view(spell).zone, Zone::Exile);
}
