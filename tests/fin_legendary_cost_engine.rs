//! A legendary creature sacrifice is a live actual and projected cost.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const BLUE: Mana = [0, 1, 0, 0, 0, 0];
const FEE: Mana = [0, 1, 0, 0, 0, 2];

const COUNTER: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Union(&[
            TargetRule::Ability,
            TargetRule::SpellKinds {
                kinds: 0,
                excluded: 1,
            },
        ]))),
        &[Instruction::Counter],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::FilteredCost {
                action: CostAction::Sacrifice,
                any: &[CostMatch::Legendary],
            },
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
        }),
        additional_mana_alternative: Some(ManaCost {
            generic: 2,
            ..ManaCost::ZERO
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const LEGENDARY_MANA_AURA: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Creature))),
    aura: Some(AuraSpec {
        kinds: 1,
        relation: -1,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        },
    }),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::AttachedLegendary],
    }],
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        cycling: false,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::Fixed(BLUE))],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn legendary_recipe(card: Card) -> CopyRecipe {
    let mut recipe = CopyRecipe::new(card);
    recipe.overrides = Some(CopyOverrides {
        legendary: Some(true),
        ..CopyOverrides::NONE
    });
    recipe
}

fn make_legendary(game: &mut Game, card: CardId) {
    game.apply_temporary_copy(
        game.object_ref(card),
        legendary_recipe(game.object_view(card).card),
        CopyDeadline::EndOfTurn,
    );
}

fn target_spell(game: &mut Game, player: Player) -> CardId {
    let spell = put(game, player.other(), "Opt", Zone::Hand);
    act(game, Action::Pass);
    cast(game, spell, None);
    act(game, Action::Pass);
    assert_eq!(game.actor(), Some(player));
    spell
}

fn announce(game: &mut Game, card: CardId, cost: u16, target: Target) {
    act(game, Action::AnnounceCast { card });
    assert!(matches!(game.state.pending, Pending::SpellCost { .. }));
    act(game, Action::ChooseSpellCost { cost });
    act(game, Action::ChooseTarget { target });
}

fn select(game: &Game, card: CardId) -> Action {
    Action::ChooseAdditionalCost {
        object: game.object_ref(card),
    }
}

#[test]
fn the_sacrifice_route_checks_live_type_supertype_and_control() {
    let _rules = fixture_rules::activate(&[(named("Spell Pierce"), &COUNTER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let controlled = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let plain = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let artifact = put(&mut game, player, "Short Bow", Zone::Battlefield);
    let opposing = put(
        &mut game,
        player.other(),
        "Llanowar Elves",
        Zone::Battlefield,
    );
    for id in [controlled, artifact, opposing] {
        make_legendary(&mut game, id);
    }
    game.record_control(game.object_ref(controlled), player, None);
    let token = game.state.objects.len() as CardId;
    game.stage_copy_creation(player, legendary_recipe(named("Bear Cub")), 1);
    assert!(!game.advance_entries());
    assert!(game.object_view(token).is_token() && game.object_view(token).is_legendary());

    let spell = put(&mut game, player, "Spell Pierce", Zone::Hand);
    let victim = target_spell(&mut game, player);
    game.state.players[player.index()].mana = BLUE;
    announce(&mut game, spell, 0, Target::Spell(victim));
    for invalid in [plain, artifact, opposing] {
        let action = select(&game, invalid);
        reject(&mut game, action);
    }
    assert!(game.legal_actions().contains(&select(&game, token)));
    let action = select(&game, controlled);
    let revision = game.revision();
    let before = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, revision, index).unwrap();
    act(&mut game, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&before).unwrap();
    assert_eq!(
        indexed.apply_index(player, revision, index),
        Err(Error::StaleRevision)
    );
    act(&mut game, Action::PayCosts { payment: BLUE });
    assert_eq!(game.object_view(controlled).zone, Zone::Graveyard);
    assert_eq!(game.object_view(controlled).owner, player.other());
    assert_eq!(game.object_view(token).zone, Zone::Battlefield);
    settle(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
}

#[test]
fn a_mana_payment_cannot_consume_its_only_legendary_grant() {
    let serum = named("Super-Soldier Serum");
    let _rules = fixture_rules::activate(&[
        (named("Spell Pierce"), &COUNTER),
        (serum, &LEGENDARY_MANA_AURA),
    ]);
    let player = Player::P1;
    let mut game = scenario(player);
    let creature = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let aura = spawn(&mut game, player, serum, Zone::Battlefield);
    game.state.objects[aura as usize].attached_to = Some(game.object_ref(creature));
    assert!(game.object_view(creature).is_legendary());
    let spell = put(&mut game, player, "Spell Pierce", Zone::Hand);
    let victim = target_spell(&mut game, player);
    game.state.players[player.index()].mana = [0; 6];

    // This Aura can pay U by sacrificing itself, but that would remove the
    // only legendary creature witness from the resulting funding world.
    reject(&mut game, Action::AnnounceCast { card: spell });
    let mut primary = game.clone();
    let land = put(&mut primary, player, "Island", Zone::Battlefield);
    announce(&mut primary, spell, 0, Target::Spell(victim));
    let selected = select(&primary, creature);
    act(&mut primary, selected);
    assert!(!primary.legal_actions().iter().any(|action| {
        matches!(action, Action::ActivateMana { card, .. } | Action::AnnounceMana { card, .. }
            if *card == aura)
    }));
    act(&mut primary, Action::TapMana { card: land });
    act(&mut primary, Action::PayCosts { payment: BLUE });
    assert_eq!(primary.object_view(creature).zone, Zone::Graveyard);
    settle(&mut primary);

    game.move_object(aura, Zone::Graveyard);
    game.state.players[player.index()].mana = FEE;
    announce(&mut game, spell, 1, Target::Spell(victim));
    act(&mut game, Action::PayCosts { payment: FEE });
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
}

const COUNTER_PAYMENT_ATTACKER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MayPaySourceCounters {
                    kind: CounterKind::Charge,
                    amount: 2,
                    skip: 1,
                },
                Instruction::Reflexive { ability: 1 },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
            program: &[Instruction::Damage(3)],
        },
    ],
    ..CardRules::EMPTY
};

#[test]
fn one_resolution_counter_cost_is_exact_and_announces_its_reflexive_target_after_payment() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &COUNTER_PAYMENT_ATTACKER)]);
    let player = Player::P0;
    let mut parent = scenario(player);
    let source = put(&mut parent, player, "Grizzly Bears", Zone::Battlefield);
    let target = put(&mut parent, player.other(), "Hill Giant", Zone::Battlefield);
    parent.add_counter(source, CounterKind::Charge, 3);
    parent.add_counter(source, CounterKind::Shield, 1);
    for _ in 0..8 {
        if parent.state.pending == Pending::Attackers {
            break;
        }
        act(&mut parent, Action::Pass);
    }
    act(&mut parent, Action::Attack { card: source });
    act(&mut parent, Action::FinishAttackers);
    let mut cannot_pay = parent.clone();
    let mut stale_source = parent.clone();
    cannot_pay.pay_counters(source, &Counters::of(CounterKind::Charge, 2));
    stale_source.move_object(source, Zone::Exile);
    stale_source.move_object(source, Zone::Battlefield);
    stale_source.add_counter(source, CounterKind::Charge, 2);
    for game in [&mut parent, &mut cannot_pay, &mut stale_source] {
        act(game, Action::Pass);
        act(game, Action::Pass);
    }
    let accept = Action::ChooseOptional { accept: true };
    let decline = Action::ChooseOptional { accept: false };
    for (branch, charge) in [(&mut cannot_pay, 1), (&mut stale_source, 2)] {
        reject(branch, accept.clone());
        assert_eq!(branch.counter_count(source, CounterKind::Charge), charge);
        assert_eq!(branch.object_view(target).zone, Zone::Battlefield);
    }

    assert!(matches!(
        parent.state.pending,
        Pending::EffectOptional { .. }
    ));
    assert_eq!(parent.counter_count(source, CounterKind::Charge), 3);
    assert!(
        !parent
            .legal_actions()
            .iter()
            .any(|action| matches!(action, Action::ChooseTarget { .. }))
    );
    let checkpoint = parent.snapshot();
    let revision = parent.revision();
    let index = parent
        .legal_actions()
        .iter()
        .position(|action| *action == accept)
        .unwrap();
    let mut raw = parent.clone();
    let mut indexed = parent.clone();
    let mut declined = parent.clone();
    drop(parent);
    assert_eq!(
        raw.apply(player.other(), accept.clone()),
        Err(Error::WrongActor)
    );
    assert_eq!(raw.snapshot(), checkpoint);
    act(&mut raw, accept.clone());
    indexed.apply_index(player, revision, index).unwrap();
    assert_eq!(raw.snapshot(), indexed.snapshot());
    indexed.restore(&checkpoint).unwrap();
    assert_eq!(
        indexed.apply_index(player, revision, index),
        Err(Error::StaleRevision)
    );
    act(&mut indexed, accept);
    act(&mut declined, decline);

    for branch in [&mut raw, &mut indexed] {
        assert_eq!(branch.counter_count(source, CounterKind::Charge), 1);
        assert_eq!(branch.counter_count(source, CounterKind::Shield), 1);
        assert_eq!(branch.object_view(target).zone, Zone::Battlefield);
        act(
            branch,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        settle(branch);
        assert_eq!(branch.object_view(target).zone, Zone::Graveyard);
    }
    assert_eq!(raw.snapshot(), indexed.snapshot());
    assert_eq!(declined.counter_count(source, CounterKind::Charge), 3);
    assert_eq!(declined.object_view(target).zone, Zone::Battlefield);
}

#[test]
fn one_resolution_counter_cost_decline_or_shortfall_runs_the_unless_branch() {
    const PAYMENT: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::End,
                relation: CastRelation::You,
                guard: StepGuard::Always,
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MayPaySourceCounters {
                    kind: CounterKind::Charge,
                    amount: 2,
                    skip: 1,
                },
                Instruction::Skip(1),
                Instruction::ReturnSourceToHand(TargetZone::Battlefield),
            ],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &PAYMENT)]);
    for amount in [1, 2] {
        let player = Player::P1;
        let mut game = scenario(player);
        let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        game.add_counter(source, CounterKind::Charge, amount);
        for _ in 0..24 {
            if game.state.step == Step::End {
                break;
            }
            let action = match game.state.pending {
                Pending::Attackers => Action::FinishAttackers,
                Pending::Blockers => Action::FinishBlockers,
                _ => Action::Pass,
            };
            act(&mut game, action);
        }
        assert_eq!(game.state.step, Step::End);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        if amount == 2 {
            let mut paid = game.clone();
            act(&mut paid, Action::ChooseOptional { accept: true });
            assert_eq!(paid.object_view(source).zone, Zone::Battlefield);
            assert_eq!(paid.counter_count(source, CounterKind::Charge), 0);
            act(&mut game, Action::ChooseOptional { accept: false });
        } else {
            assert!(!matches!(
                game.state.pending,
                Pending::EffectOptional { .. }
            ));
        }
        assert_eq!(game.object_view(source).zone, Zone::Hand);
    }
}
