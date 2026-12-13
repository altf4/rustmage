use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const OWN_GRAVE: TargetRule = TargetRule::Object {
    zone: TargetZone::Graveyard,
    kinds: 0,
    relation: 0,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};
const fn grave_targets(constraint: TargetGroupConstraint) -> TargetPlan {
    TargetPlan::Single(TargetSpec {
        rule: TargetRule::Grouped {
            base: &OWN_GRAVE,
            constraint,
        },
        min: 0,
        max: usize::MAX,
    })
}
const X: CardExtras = CardExtras {
    x_symbols: 1,
    ..CardExtras::EMPTY
};
const REST: CardRules = CardRules {
    effect: Effect::Spell(
        grave_targets(TargetGroupConstraint::DistinctManaValues),
        &[
            Instruction::TargetsExactlyX,
            Instruction::ReturnToHandCounted,
            Instruction::IfAmountAtLeast {
                value: AmountValue::MovedCount,
                minimum: 2,
                skip: 1,
            },
            Instruction::SetControllerLifeToStarting,
        ],
    ),
    extras: &X,
    ..CardRules::EMPTY
};
const BOUNDED: CardRules = CardRules {
    effect: Effect::Spell(
        grave_targets(TargetGroupConstraint::TotalManaValueAtMostX),
        &[
            Instruction::UpToTargets(AmountValue::ChosenX),
            Instruction::ReturnAllTargetsToHand,
        ],
    ),
    extras: &X,
    ..CardRules::EMPTY
};
const MODAL_ENTRY: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &X,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Gain one life",
                targets: TargetPlan::NONE,
                program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
            },
            SpellMode {
                text: "Return up to X cards with total mana value at most X",
                targets: grave_targets(TargetGroupConstraint::TotalManaValueAtMostX),
                program: &[
                    Instruction::UpToTargets(AmountValue::ChosenX),
                    Instruction::ReturnAllTargetsToHand,
                ],
            },
            SpellMode {
                text: "Return one card with mana value at most X",
                targets: TargetPlan::Single(TargetSpec::one(TargetRule::ManaValueAtMost {
                    base: &OWN_GRAVE,
                    amount: AmountValue::ChosenX,
                    maximum: None,
                })),
                program: &[Instruction::ReturnAllTargetsToHand],
            },
        ])],
    }],
    ..CardRules::EMPTY
};

fn reach_entry_mode(game: &mut Game) {
    for _ in 0..16 {
        if matches!(game.state.pending, Pending::Modes { .. }) {
            return;
        }
        choose(game, |a| {
            matches!(a, Action::Pass | Action::PutTrigger { .. })
        });
    }
    panic!("entry never offered a mode");
}

#[test]
fn modal_entry_binds_both_cast_x_budgets_before_the_first_target() {
    let _fixture = fixture_rules::activate(&[(Card::GrizzlyBears, &MODAL_ENTRY)]);
    let p = Player::P1;
    let mut root = scenario(p);
    let creature = put(&mut root, p, "Grizzly Bears", Zone::Hand);
    let zero = put(&mut root, p, "Forest", Zone::Graveyard);
    let other_zero = put(&mut root, p, "Island", Zone::Graveyard);
    let one = put(&mut root, p, "Llanowar Elves", Zone::Graveyard);
    let two = put(&mut root, p, "Goblin Piker", Zone::Graveyard);
    let foreign = put(&mut root, p.other(), "Forest", Zone::Graveyard);
    let ooze = put(&mut root, p, "Scavenging Ooze", Zone::Battlefield);
    act(&mut root, Action::AnnounceCast { card: creature });
    for x in [0, 1, 2] {
        let mut g = root.clone();
        act(&mut g, Action::ChooseX { value: x });
        pay(&mut g);
        reach_entry_mode(&mut g);
        let view = g.observe(p);
        let choice = Action::ChooseMode { mode: 1 };
        let index = view.actions.iter().position(|a| *a == choice).unwrap();
        let before = g.snapshot();
        let mut raw = g.clone();
        act(&mut raw, choice.clone());
        g.apply_index(p, view.revision, index).unwrap();
        assert_eq!(raw.snapshot(), g.snapshot());
        raw.restore(&before).unwrap();
        act(&mut raw, choice);
        assert_eq!(raw.snapshot(), g.snapshot());
        reject(&mut g, select(foreign));
        match x {
            0 => {
                reject(&mut g, select(zero));
                settle(&mut g);
                assert_eq!(g.object_view(zero).zone, Zone::Graveyard);
            }
            1 => {
                reject(&mut g, select(two));
                act(&mut g, select(zero));
                reject(&mut g, select(other_zero));
                settle(&mut g);
                assert_eq!(g.object_view(zero).zone, Zone::Hand);
            }
            _ => {
                act(&mut g, select(two));
                reject(&mut g, select(one));
                act(&mut g, select(zero));
                reject(&mut g, select(other_zero));
                let trigger = g.state.stack.last().unwrap();
                assert_eq!(
                    (trigger.mode, trigger.x, trigger.targets.len()),
                    (Some(1), Some(2), 2)
                );
                let known = g.snapshot();
                act(
                    &mut g,
                    Action::AnnounceActivate {
                        card: ooze,
                        ability: 0,
                        counter_payment: Counters::default(),
                    },
                );
                act(&mut g, select(two));
                pay(&mut g);
                settle(&mut g);
                assert_eq!(g.object_view(two).zone, Zone::Exile);
                assert_eq!(g.object_view(zero).zone, Zone::Hand);
                g.restore(&known).unwrap();
                settle(&mut g);
                assert_eq!(g.object_view(two).zone, Zone::Hand);
                assert_eq!(g.object_view(zero).zone, Zone::Hand);
            }
        }
        assert_eq!(g.object_view(other_zero).zone, Zone::Graveyard);
    }
}

const COPY_CREATURE_SPELL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::YourSpell)),
        &[Instruction::CopyTargetSpell {
            group: 0,
            retarget: false,
            exceptions: CopyExceptions::NONE,
        }],
    ),
    ..CardRules::EMPTY
};
const NON_X_MODAL_ENTRY: CardRules = CardRules {
    extras: &CardExtras::EMPTY,
    ..MODAL_ENTRY
};

#[test]
fn copied_permanent_spell_retains_x_and_an_entry_without_x_checks_required_targets_at_zero() {
    let _fixture = fixture_rules::activate(&[
        (Card::GrizzlyBears, &MODAL_ENTRY),
        (Card::HillGiant, &NON_X_MODAL_ENTRY),
        (Card::Shock, &COPY_CREATURE_SPELL),
    ]);
    let p = Player::P0;
    let mut game = scenario(p);
    let one = put(&mut game, p, "Llanowar Elves", Zone::Graveyard);
    let two = put(&mut game, p, "Goblin Piker", Zone::Graveyard);
    let original = put(&mut game, p, "Grizzly Bears", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: original });
    act(&mut game, Action::ChooseX { value: 1 });
    pay(&mut game);
    let spell_id = game.state.stack.last().unwrap().id;
    let copy = put(&mut game, p, "Shock", Zone::Hand);
    cast(&mut game, copy, Some(Target::Stack(spell_id)));
    reach_entry_mode(&mut game);
    assert_eq!(game.object_view(original).zone, Zone::Stack);
    act(&mut game, Action::ChooseMode { mode: 2 });
    reject(&mut game, select(two));
    act(&mut game, select(one));
    let trigger = game.state.stack.last().unwrap();
    assert_eq!(trigger.x, Some(1));
    let copied_permanent = game.object_view(trigger.source.unwrap().id);
    assert!(copied_permanent.is_token());
    assert!(!copied_permanent.entered_from_cast_spell);
    reach_entry_mode(&mut game);
    assert_eq!(game.object_view(one).zone, Zone::Hand);
    assert_eq!(game.object_view(original).zone, Zone::Battlefield);
    act(&mut game, Action::ChooseMode { mode: 0 });
    settle(&mut game);
    assert_eq!(game.observe(p).players[p.index()].life, 21);

    let mut game = scenario(p);
    let one = put(&mut game, p, "Llanowar Elves", Zone::Graveyard);
    let entrant = put(&mut game, p, "Hill Giant", Zone::Graveyard);
    let reanimate = put(&mut game, p, "Zombify", Zone::Hand);
    let mut no_zero = game.clone();
    cast(&mut no_zero, reanimate, Some(Target::Card(entrant)));
    reach_entry_mode(&mut no_zero);
    assert_eq!(no_zero.state.announcing.as_ref().unwrap().item.x, None);
    assert!(!no_zero.object_view(entrant).entered_from_cast_spell);
    let required = Action::ChooseMode { mode: 2 };
    reject(&mut no_zero, required.clone());
    act(&mut no_zero, Action::ChooseMode { mode: 1 });
    reject(&mut no_zero, select(one));
    settle(&mut no_zero);
    assert_eq!(no_zero.object_view(one).zone, Zone::Graveyard);
    let zero = put(&mut game, p, "Forest", Zone::Graveyard);
    cast(&mut game, reanimate, Some(Target::Card(entrant)));
    reach_entry_mode(&mut game);
    act(&mut game, required);
    reject(&mut game, select(one));
    act(&mut game, select(zero));
    settle(&mut game);
    assert_eq!(game.object_view(zero).zone, Zone::Hand);
}

fn select(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(id),
    }
}

#[test]
fn exactly_x_distinct_values_limit_the_announcement_and_only_actual_returns_set_life() {
    let _fixture = fixture_rules::activate(&[(Card::Shock, &REST)]);
    let owner = Player::P1;
    let mut game = scenario(owner);
    game.state.players[owner.index()].mana = [0, 0, 0, 1, 0, 5];
    let spell = put(&mut game, owner, "Shock", Zone::Hand);
    let a = put(&mut game, owner, "Forest", Zone::Graveyard);
    let duplicate = put(&mut game, owner, "Island", Zone::Graveyard);
    let b = put(&mut game, owner, "Grizzly Bears", Zone::Graveyard);
    put(&mut game, owner.other(), "Murder", Zone::Graveyard);
    act(&mut game, Action::AnnounceCast { card: spell });
    assert_eq!(
        game.x_choice().unwrap().intervals.last().unwrap().maximum,
        2
    );
    reject(&mut game, Action::ChooseX { value: 3 });
    act(&mut game, Action::ChooseX { value: 2 });
    act(&mut game, select(a));
    reject(&mut game, select(duplicate));
    reject(&mut game, Action::FinishTargets);
    act(&mut game, select(b));
    pay(&mut game);
    for initial in [9, 20, 31] {
        for remove in [false, true] {
            let mut branch = game.clone();
            branch.state.players[owner.index()].life = initial;
            if remove {
                branch.move_object(a, Zone::Exile);
            }
            settle(&mut branch);
            assert_eq!(branch.object_view(b).zone, Zone::Hand);
            assert_eq!(branch.object_view(duplicate).zone, Zone::Graveyard);
            assert_eq!(
                branch.state.players[owner.index()].life,
                if remove { initial } else { 20 }
            );
        }
    }
}

#[test]
fn the_x_target_count_and_total_value_are_both_enforced_after_binding() {
    let _fixture = fixture_rules::activate(&[(Card::Shock, &BOUNDED)]);
    let owner = Player::P0;
    let mut game = scenario(owner);
    game.state.players[owner.index()].mana = [0, 0, 0, 1, 0, 2];
    let spell = put(&mut game, owner, "Shock", Zone::Hand);
    let zero = put(&mut game, owner, "Forest", Zone::Graveyard);
    let second_zero = put(&mut game, owner, "Plains", Zone::Graveyard);
    let one = put(&mut game, owner, "Opt", Zone::Graveyard);
    let two = put(&mut game, owner, "Grizzly Bears", Zone::Graveyard);
    act(&mut game, Action::AnnounceCast { card: spell });
    let mut no_targets = game.clone();
    act(&mut no_targets, Action::ChooseX { value: 0 });
    reject(&mut no_targets, select(zero));
    if no_targets.legal_actions().contains(&Action::FinishTargets) {
        act(&mut no_targets, Action::FinishTargets);
    }
    pay(&mut no_targets);
    settle(&mut no_targets);
    assert_eq!(no_targets.object_view(zero).zone, Zone::Graveyard);
    act(&mut game, Action::ChooseX { value: 2 });
    act(&mut game, select(two));
    reject(&mut game, select(one));
    act(&mut game, select(zero));
    reject(&mut game, select(second_zero));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(zero).zone, Zone::Hand);
    assert_eq!(game.object_view(two).zone, Zone::Hand);
    assert_eq!(game.object_view(one).zone, Zone::Graveyard);
}

const DIVIDE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1 | 64,
                relation: -1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            min: 0,
            max: usize::MAX,
        }),
        &[
            Instruction::TargetsExactlyX,
            Instruction::DamageDivided { total: 8 },
        ],
    ),
    extras: &X,
    ..CardRules::EMPTY
};

#[test]
fn fixed_damage_can_have_zero_targets_and_each_positive_x_recipient_needs_a_positive_share() {
    let _fixture = fixture_rules::activate(&[(Card::Shock, &DIVIDE)]);
    let p = Player::P0;
    let mut g = scenario(p);
    g.state.players[p.index()].mana = [0, 0, 0, 3, 0, 12];
    let spell = put(&mut g, p, "Shock", Zone::Hand);
    let creatures: Vec<_> = (0..10)
        .map(|_| put(&mut g, p.other(), "Hill Giant", Zone::Battlefield))
        .collect();
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, Action::ChooseX { value: 9 });
    assert!(g.legal_actions().contains(&Action::ChooseX { value: 8 }));
    let mut empty = g.clone();
    act(&mut empty, Action::ChooseX { value: 0 });
    if empty.legal_actions().contains(&Action::FinishTargets) {
        act(&mut empty, Action::FinishTargets);
    }
    pay(&mut empty);
    settle(&mut empty);
    assert_eq!(empty.object_view(spell).zone, Zone::Graveyard);
    assert!(creatures.iter().all(|c| empty.object_view(*c).damage == 0));

    act(&mut g, Action::ChooseX { value: 2 });
    act(&mut g, select(creatures[0]));
    reject(&mut g, Action::FinishTargets);
    reject(&mut g, select(creatures[0]));
    act(&mut g, select(creatures[1]));
    reject(&mut g, Action::AllocateTargetAmount { amount: 8 });
    act(&mut g, Action::AllocateTargetAmount { amount: 7 });
    act(&mut g, Action::AllocateTargetAmount { amount: 1 });
    pay(&mut g);
    g.move_object(creatures[0], Zone::Hand);
    settle(&mut g);
    assert_eq!(g.object_view(creatures[1]).damage, 1);
}
