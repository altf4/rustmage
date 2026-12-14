//! Rules supplied by the two faces of Reidane.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const WINTER: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentSnowLandsEnterTapped],
    }],
    ..CardRules::EMPTY
};
const SNOW: CardRules = CardRules {
    extras: &CardExtras {
        snow: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const COPY_LAND_AS_SNOW: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        entry_copy: Some(EntryCopySpec {
            filters: &[BattlefieldFilter {
                kinds: 2,
                relation: 0,
                nonland: false,
                tapped: None,
                without: Keywords::NONE,
                subtype: None,
                max_mana: u32::MAX,
            }],
            optional: true,
        }),
        entry_copy_options: Some(&EntryCopyOptions {
            exceptions: CopyExceptions {
                add_snow: true,
                ..CopyExceptions::NONE
            },
            ..EntryCopyOptions::DEFAULT
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn only_opposing_snow_lands_enter_tapped_including_basics_and_prospective_copies() {
    let giant = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[
        (giant, &WINTER),
        (Card::Island, &SNOW),
        (Card::GrizzlyBears, &COPY_LAND_AS_SNOW),
    ]);
    let owner = Player::P0;
    for actor in [owner, owner.other()] {
        let mut game = scenario(actor);
        spawn(&mut game, owner, giant, Zone::Battlefield);
        let snow = put(&mut game, actor, "Island", Zone::Hand);
        let ordinary = put(&mut game, actor, "Plains", Zone::Hand);
        let mut snow_branch = game.clone();
        act(&mut snow_branch, Action::PlayLand { card: snow });
        assert!(snow_branch.object_view(snow).snow);
        assert_eq!(snow_branch.object_view(snow).tapped, actor != owner);
        act(&mut game, Action::PlayLand { card: ordinary });
        assert!(!game.object_view(ordinary).tapped);
        let copy = put(&mut game, actor, "Grizzly Bears", Zone::Hand);
        cast(&mut game, copy, None);
        while game.state.pending == Pending::Priority {
            act(&mut game, Action::Pass);
        }
        let choice = Action::ChooseEntryCopy {
            object: Some(game.object_ref(ordinary)),
        };
        let saved = game.snapshot();
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == choice)
            .unwrap();
        let mut indexed = game.clone();
        indexed
            .apply_index(actor, indexed.revision(), index)
            .unwrap();
        act(&mut game, choice);
        assert_eq!(game.snapshot(), indexed.snapshot());
        settle(&mut game);
        assert!(game.object_view(copy).snow);
        assert_ne!(game.object_view(copy).kinds & 2, 0);
        assert_eq!(game.object_view(copy).tapped, actor != owner);
        indexed.restore(&saved).unwrap();
        act(&mut indexed, Action::ChooseEntryCopy { object: None });
        settle(&mut indexed);
        assert_eq!(indexed.object_view(copy).card, Card::GrizzlyBears);
        assert_eq!(indexed.object_view(copy).kinds & 2, 0);
        assert!(!indexed.object_view(copy).tapped);
    }
}

const LEVY: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::OpponentNoncreatureSpellTaxAtManaValue {
                minimum: 4,
                generic: 2,
            },
        ],
    }],
    ..CardRules::EMPTY
};
const GAIN_X: CardRules = CardRules {
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GainLifeScaled(
            PlayerSet::Controller,
            AmountValue::ChosenX,
        )],
    ),
    ..CardRules::EMPTY
};
const ZERO: ManaCost = ManaCost {
    colored: [0; 6],
    generic: 0,
};
const FREE_ALTERNATIVE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GainLife(PlayerSet::Controller, 1)],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SelfAlternativeManaCost(ZERO)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn the_declared_x_crosses_the_tax_threshold_independently_of_the_mana_paid() {
    let x_card = Card::from_name("Light Up the Night").unwrap();
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &LEVY), (x_card, &GAIN_X)]);
    let p = Player::P0;
    for controller in [p, p.other()] {
        let mut g = scenario(p);
        spawn(&mut g, controller, Card::HillGiant, Zone::Battlefield);
        let spell = spawn(&mut g, p, x_card, Zone::Hand);
        let original = g.snapshot();
        for (chosen, colorless) in [(2, 2), (3, 3), (3, 5)] {
            g.state.players[p.index()].mana = [0, 0, 0, 1, 0, colorless];
            act(&mut g, Action::AnnounceCast { card: spell });
            let taxed = controller != p && chosen >= 3;
            if colorless < chosen + 2 * u32::from(taxed) {
                reject(&mut g, Action::ChooseX { value: chosen });
            } else {
                act(&mut g, Action::ChooseX { value: chosen });
                pay(&mut g);
                let item = g.state.stack.last().unwrap();
                assert_eq!(item.mana_value(), u64::from(chosen + 1));
                assert_eq!(
                    item.cast.unwrap().payment,
                    [0, 0, 0, 1, 0, chosen + 2 * u32::from(taxed)]
                );
                settle(&mut g);
                assert_eq!(g.state.players[p.index()].life, 20 + i128::from(chosen));
            }
            g.restore(&original).unwrap();
        }
    }
}

#[test]
fn an_expensive_noncreature_reverse_face_pays_the_increase_even_at_a_zero_alternative_price() {
    let spell = Card::from_name("Day of Judgment").unwrap();
    let provider = Card::from_name("Serra Angel").unwrap();
    let scope = fixture_rules::activate(&[(provider, &LEVY), (spell, &FREE_ALTERNATIVE)]);
    let creature = Card::from_name("Solemn Simulacrum").unwrap();
    scope.pair_faces(creature, spell);
    let p = Player::P1;
    let mut g = scenario(p);
    spawn(&mut g, p.other(), provider, Zone::Battlefield);
    let card = spawn(&mut g, p, creature, Zone::Hand);
    let free_face = Action::AnnouncePrintedManaAlternative {
        object: g.object_ref(card),
        face: CastFace::Back,
        cost: ZERO,
        flash_surcharge: false,
        origin: rustmage::PaidCastOrigin::Ordinary,
    };
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 1];
    reject(&mut g, free_face.clone());
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 2];
    let mut front = g.clone();
    act(&mut g, free_face);
    pay(&mut g);
    let item = g.state.stack.last().unwrap();
    assert_eq!(item.source.unwrap().card, spell);
    assert_eq!(item.mana_value(), 4);
    assert_eq!(item.cast.unwrap().payment, [0, 0, 0, 0, 0, 2]);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 21);

    front.state.players[p.index()].mana = [0, 0, 0, 0, 0, 4];
    act(&mut front, Action::AnnounceCast { card });
    pay(&mut front);
    let original = front.state.stack.last().unwrap();
    assert_eq!(original.source.unwrap().card, creature);
    assert_eq!(original.mana_value(), 4);
    assert_eq!(original.cast.unwrap().payment, [0, 0, 0, 0, 0, 4]);
}

const WARD_DAMAGE: ReplacementSpec =
    ReplacementSpec::PreventOpposingDamageToControllerOrPermanent(1);
const SHIELD: CardRules = CardRules {
    effect: Effect::Creature(3, 6),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, WARD_DAMAGE)],
    }],
    extras: &CardExtras {
        replacement_effects: &[WARD_DAMAGE],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const SWEEP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DamagePlayersAndTheirCreatures {
            players: PlayerSet::Each,
            amount: AmountValue::Fixed(3),
        }],
    ),
    ..CardRules::EMPTY
};
const NO_PREVENTION: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DamageCannotBePreventedThisTurn],
    ),
    ..CardRules::EMPTY
};
const MULTIPLY: ReplacementSpec = ReplacementSpec::MultiplyControlledDamage(2);
const AMPLIFIER: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, MULTIPLY)],
    }],
    extras: &CardExtras {
        replacement_effects: &[MULTIPLY],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn each_recipient_including_the_shield_itself_prevents_only_opposing_preventable_damage() {
    let shield = Card::from_name("Serra Angel").unwrap();
    let _rules = fixture_rules::activate(&[
        (shield, &SHIELD),
        (Card::Divination, &SWEEP),
        (Card::from_name("Opt").unwrap(), &NO_PREVENTION),
    ]);
    let owner = Player::P0;
    for caster in [owner, owner.other()] {
        let mut base = scenario(caster);
        let source = spawn(&mut base, owner, shield, Zone::Battlefield);
        let friendly = put(&mut base, owner, "Shivan Dragon", Zone::Battlefield);
        let enemy = put(&mut base, owner.other(), "Shivan Dragon", Zone::Battlefield);
        let sweep = put(&mut base, caster, "Divination", Zone::Hand);
        let forbid = put(&mut base, caster, "Opt", Zone::Hand);
        for unpreventable in [false, true] {
            let mut g = base.clone();
            if unpreventable {
                cast(&mut g, forbid, None);
                settle(&mut g);
            }
            cast(&mut g, sweep, None);
            settle(&mut g);
            let expected = if caster != owner && !unpreventable {
                2
            } else {
                3
            };
            assert_eq!(g.state.players[owner.index()].life, 20 - expected);
            assert_eq!(g.state.players[owner.other().index()].life, 17);
            assert_eq!(g.object_view(source).damage, expected);
            assert_eq!(g.object_view(friendly).damage, expected);
            assert_eq!(g.object_view(enemy).damage, 3);
        }
    }
}

#[test]
fn the_damaged_player_orders_the_shield_and_a_damage_multiplier_independently() {
    let shield = Card::from_name("Serra Angel").unwrap();
    let amp = Card::from_name("Anthem of Champions").unwrap();
    let _rules = fixture_rules::activate(&[(shield, &SHIELD), (amp, &AMPLIFIER)]);
    let p = Player::P0;
    let q = p.other();
    let mut game = scenario(p);
    let ward = spawn(&mut game, q, shield, Zone::Battlefield);
    let doubler = spawn(&mut game, p, amp, Zone::Battlefield);
    let shock = put(&mut game, p, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Player(q)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let saved = game.snapshot();
    for (first, life) in [(ward, 18), (doubler, 17)] {
        assert_eq!(game.actor(), Some(q));
        let choice = Action::ChooseReplacement {
            source: game.object_ref(first),
            ability: 0,
        };
        let position = game
            .legal_actions()
            .iter()
            .position(|a| *a == choice)
            .unwrap();
        let mut indexed = game.clone();
        indexed
            .apply_index(q, indexed.revision(), position)
            .unwrap();
        act(&mut game, choice);
        assert_eq!(game.snapshot(), indexed.snapshot());
        settle(&mut game);
        assert_eq!(game.state.players[q.index()].life, life);
        game.restore(&saved).unwrap();
    }
}

#[test]
fn simultaneous_attackers_each_lose_one_damage_and_lifelink_uses_the_amount_dealt() {
    let shield = Card::from_name("Serra Angel").unwrap();
    let _rules = fixture_rules::activate(&[(shield, &SHIELD)]);
    let p = Player::P0;
    let q = p.other();
    let mut game = scenario(p);
    spawn(&mut game, q, shield, Zone::Battlefield);
    let attackers = ["Grizzly Bears", "Vampire Nighthawk", "Healer's Hawk"]
        .map(|name| put(&mut game, p, name, Zone::Battlefield));
    for _ in 0..32 {
        if game.state.pending == Pending::Attackers {
            break;
        }
        act(&mut game, Action::Pass);
    }
    for card in attackers {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    for _ in 0..48 {
        if game.state.players[q.index()].life < 20 {
            break;
        }
        match game.state.pending {
            Pending::Blockers => act(&mut game, Action::FinishBlockers),
            Pending::Damage => {
                let range = game.damage_assignment_range().unwrap();
                act(
                    &mut game,
                    Action::AssignDamage {
                        target: range.target,
                        amount: range.maximum,
                    },
                );
            }
            Pending::Priority => act(&mut game, Action::Pass),
            _ => panic!("unexpected combat decision {:?}", game.state.pending),
        }
    }
    assert_eq!(game.state.players[q.index()].life, 18);
    assert_eq!(game.state.players[p.index()].life, 21);
}

const TARGET_TOLL: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OpponentTargetsControllerOrOtherPermanent,
        targets: TargetPlan::NONE,
        program: &[Instruction::CounterUnlessPay {
            cost: ManaCost {
                colored: [0; 6],
                generic: 1,
            },
            subject: CounterSubject::RelatedAbilityController,
            exile: false,
            unpaid_skip: 0,
        }],
    }],
    ..CardRules::EMPTY
};
const TWO_TARGETS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Any),
            TargetSpec::one(TargetRule::Any),
        ]),
        &[Instruction::GainLife(PlayerSet::Controller, 5)],
    ),
    ..CardRules::EMPTY
};

fn order_target_triggers(game: &mut Game) {
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(game, |action| matches!(action, Action::PutTrigger { .. }));
    }
}
fn toll_decision(game: &mut Game, payer: Player, victim: u64, paid: bool) {
    act(game, Action::Pass);
    act(game, Action::Pass);
    let request = game.observe(payer).resolution_payment.unwrap();
    assert_eq!(
        (request.payer, request.victim, request.cost.generic),
        (payer, Some(victim), 1)
    );
    if paid {
        choose(game, |action| {
            matches!(action, Action::PayResolutionMana { .. })
        });
    } else {
        let decline = Action::DeclineResolutionMana;
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == decline)
            .unwrap();
        let saved = game.snapshot();
        let mut indexed = game.clone();
        indexed
            .apply_index(payer, indexed.revision(), index)
            .unwrap();
        act(game, decline);
        assert_eq!(indexed.snapshot(), game.snapshot());
        indexed.restore(&saved).unwrap();
        assert_eq!(
            indexed.observe(payer).resolution_payment.unwrap().victim,
            Some(victim)
        );
    }
}

#[test]
fn only_distinct_protected_targets_create_tolls_on_the_exact_opposing_spell() {
    let _scope = fixture_rules::activate(&[
        (Card::HillGiant, &TARGET_TOLL),
        (Card::Divination, &TWO_TARGETS),
    ]);
    let owner = Player::P1;
    for caster in [owner, owner.other()] {
        let mut base = scenario(caster);
        let shield = spawn(&mut base, owner, Card::HillGiant, Zone::Battlefield);
        let ally = put(&mut base, owner, "Grizzly Bears", Zone::Battlefield);
        let spell = spawn(&mut base, caster, Card::Divination, Zone::Hand);
        let player = Target::Player(owner);
        let creature = Target::Card(ally);
        for (targets, opposing_tolls) in [
            ([player, creature], 2usize),
            ([player, player], 1),
            ([creature, creature], 1),
            ([Target::Card(shield), Target::Player(owner.other())], 0),
        ] {
            let mut g = base.clone();
            announce(&mut g, spell, &targets);
            order_target_triggers(&mut g);
            let expected = if caster == owner { 0 } else { opposing_tolls };
            assert_eq!(g.state.stack.len(), 1 + expected);
            let victim = g.state.stack[0].id;
            for toll in &g.state.stack[1..] {
                assert_eq!(toll.source.unwrap().id, shield);
                assert!(toll.targets.is_empty());
                assert_eq!(toll.related_stack.unwrap().id, victim);
            }
            let mut decline = g.clone();
            for _ in 0..expected {
                toll_decision(&mut g, caster, victim, true);
                toll_decision(&mut decline, caster, victim, false);
            }
            settle(&mut g);
            settle(&mut decline);
            assert_eq!(g.state.players[caster.index()].life, 25);
            assert_eq!(
                decline.state.players[caster.index()].life,
                if expected == 0 { 25 } else { 20 }
            );
            assert_eq!(decline.object_view(spell).zone, Zone::Graveyard);
        }
    }
}

const ABILITY_SOURCE: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    activated: &[ActivatedAbility {
        cost: ActivationCost::ZERO,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Any)),
        program: &[Instruction::Damage(2)],
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Any)),
        program: &[Instruction::Damage(2)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn an_entry_trigger_and_an_activation_can_each_be_countered_after_their_target_is_chosen() {
    let _scope = fixture_rules::activate(&[
        (Card::HillGiant, &TARGET_TOLL),
        (Card::GrizzlyBears, &ABILITY_SOURCE),
    ]);
    let p = Player::P0;
    let q = p.other();
    let mut game = scenario(p);
    let shield = put(&mut game, q, "Hill Giant", Zone::Battlefield);
    let source = put(&mut game, p, "Grizzly Bears", Zone::Hand);
    let target = put(&mut game, q, "Shivan Dragon", Zone::Battlefield);
    cast(&mut game, source, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(q),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    order_target_triggers(&mut game);
    let entering = game.state.stack[0].id;
    assert!(matches!(
        game.state.stack[0].kind,
        StackKind::TriggeredAbility { .. }
    ));
    assert_eq!(game.state.stack.len(), 2);
    toll_decision(&mut game, p, entering, false);
    settle(&mut game);
    assert_eq!(game.state.players[q.index()].life, 20);
    let activate = Action::AnnounceActivate {
        card: source,
        ability: 0,
        counter_payment: Counters::default(),
    };
    act(&mut game, activate);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);
    order_target_triggers(&mut game);
    let activated = game.state.stack[0].id;
    assert_ne!(activated, entering);
    assert!(matches!(
        game.state.stack[0].kind,
        StackKind::ActivatedAbility { .. }
    ));
    assert_eq!(game.state.stack.len(), 2);
    // The triggered ability survives its source leaving before resolution.
    if game.actor() != Some(q) {
        act(&mut game, Action::Pass);
    }
    let rescue = put(&mut game, q, "Unsummon", Zone::Hand);
    cast(&mut game, rescue, Some(Target::Card(shield)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.object_view(shield).zone, Zone::Hand);
    let mut allow = game.clone();
    toll_decision(&mut game, p, activated, false);
    toll_decision(&mut allow, p, activated, true);
    settle(&mut game);
    settle(&mut allow);
    assert_eq!(game.object_view(target).damage, 0);
    assert_eq!(allow.object_view(target).damage, 2);
}

#[test]
fn a_retargeted_copy_pays_for_its_final_distinct_targets_and_countering_it_leaves_the_original() {
    let _scope = fixture_rules::activate(&[
        (Card::HillGiant, &TARGET_TOLL),
        (Card::Divination, &TWO_TARGETS),
    ]);
    let p = Player::P1;
    let q = p.other();
    let mut game = scenario(p);
    let shield = put(&mut game, q, "Hill Giant", Zone::Battlefield);
    let teacher = put(&mut game, p, "Teach by Example", Zone::Hand);
    let spell = put(&mut game, p, "Divination", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: teacher });
    if matches!(game.state.pending, Pending::SpellCost { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::ChooseSpellCost { .. })
        });
    }
    pay(&mut game);
    settle(&mut game);
    announce(&mut game, spell, &[Target::Player(p), Target::Card(shield)]);
    for _ in 0..16 {
        if game.observe(p).retarget.is_some() {
            break;
        }
        choose(&mut game, |a| {
            matches!(a, Action::Pass | Action::PutTrigger { .. })
        });
    }
    assert!(game.observe(p).retarget.is_some());
    let original = game.state.stack[0].id;
    for index in [0, 1] {
        act(
            &mut game,
            Action::SetStackTarget {
                index,
                target: Target::Player(q),
            },
        );
    }
    assert!(game.state.pending_triggers.is_empty());
    act(&mut game, Action::FinishStackTargets);
    order_target_triggers(&mut game);
    assert_eq!(game.state.stack.len(), 3);
    let copy = game.state.stack[1].id;
    assert_ne!(copy, original);
    assert!(game.state.stack[1].is_copy);
    assert_eq!(game.state.stack[2].related_stack.unwrap().id, copy);
    toll_decision(&mut game, p, copy, false);
    assert_eq!(game.state.stack.len(), 1);
    assert_eq!(game.state.stack[0].id, original);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 25);
}
