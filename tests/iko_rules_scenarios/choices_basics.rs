//! Public and private resolution choices, exact stack targets and discarded facts.
use super::choices_common::*;
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const KEEP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SacrificeNonlandsExceptTypeChoices {
            by_controller: false,
        }],
    ),
    ..CardRules::EMPTY
};
const KEEP_BOTH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SacrificeNonlandsExceptTypeChoices {
            by_controller: true,
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn keeping_nonlands_allows_a_repeated_object_and_defers_all_sacrifices() {
    let p = Player::P1;
    for (rules, second) in [(&KEEP, p.other()), (&KEEP_BOTH, p)] {
        let _fixture = fixture_rules::activate(&[(Card::Divination, rules)]);
        let mut g = scenario(p);
        let both = put(&mut g, p, "Gingerbrute", Zone::Battlefield);
        let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let land = put(&mut g, p, "Scene of the Crime", Zone::Battlefield);
        let other = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
        let unsaved = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        let spell = put(&mut g, p, "Divination", Zone::Hand);
        cast(&mut g, spell, None);
        resolve(&mut g);
        let first = pick(&g, both);
        assert_eq!(g.legal_actions(), [Action::Concede, first.clone()]);
        reject(&mut g, Action::FinishEffectChoice);
        branch(&mut g, first.clone());
        assert!(g.legal_actions().contains(&pick(&g, bear)));
        act(&mut g, first);
        assert_eq!(g.actor(), Some(second));
        for viewer in [p, p.other()] {
            let view = g.observe(viewer).effect_choice.unwrap();
            assert_eq!(view.selected[p.index()], [g.object_ref(both); 2]);
            assert_eq!(
                view.candidates,
                [g.object_ref(other), g.object_ref(unsaved)]
            );
        }
        assert_eq!(g.object_view(bear).zone, Zone::Battlefield);
        let last = pick(&g, other);
        branch(&mut g, last);
        settle(&mut g);
        for card in [both, land, other] {
            assert_eq!(g.object_view(card).zone, Zone::Battlefield);
        }
        for card in [bear, unsaved] {
            assert_eq!(g.object_view(card).zone, Zone::Graveyard);
        }
    }
}

#[test]
fn keeping_permanents_by_type_allows_a_land_to_fill_an_artifact_slot() {
    const RULES: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::SacrificeNonlandsExceptChosenPermanentsByType],
        ),
        ..CardRules::EMPTY
    };
    let _fixture = fixture_rules::activate(&[(Card::Divination, &RULES)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let land = put(&mut game, player, "Scene of the Crime", Zone::Battlefield);
    let artifact = put(&mut game, player, "Gingerbrute", Zone::Battlefield);
    let creature = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let opposing_creature = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let opposing_land = put(&mut game, player.other(), "Forest", Zone::Battlefield);
    let spell = put(&mut game, player, "Divination", Zone::Hand);
    cast(&mut game, spell, None);
    resolve(&mut game);

    assert_eq!(
        game.observe(player.other())
            .effect_choice
            .unwrap()
            .candidates,
        [game.object_ref(land), game.object_ref(artifact)]
    );
    let illegal = pick(&game, creature);
    reject(&mut game, illegal);
    let chosen_land = pick(&game, land);
    branch(&mut game, chosen_land);
    let chosen_creature = pick(&game, creature);
    branch(&mut game, chosen_creature);
    assert_eq!(game.actor(), Some(player));
    assert_eq!(game.object_view(artifact).zone, Zone::Battlefield);
    let chosen_opposing_creature = pick(&game, opposing_creature);
    branch(&mut game, chosen_opposing_creature);
    settle(&mut game);

    assert_eq!(game.object_view(artifact).zone, Zone::Graveyard);
    for id in [land, creature, opposing_creature, opposing_land] {
        assert_eq!(game.object_view(id).zone, Zone::Battlefield);
    }
}

const EXILE_PARITY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ChooseManaValueParityExileCreatures],
    ),
    ..CardRules::EMPTY
};

#[test]
fn parity_exiles_even_indestructible_creatures_on_both_sides() {
    let _fixture = fixture_rules::activate(&[(Card::Divination, &EXILE_PARITY)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let even = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let odd = put(&mut g, p.other(), "Savannah Lions", Zone::Battlefield);
    g.state.objects[other as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
    let spell = put(&mut g, p, "Divination", Zone::Hand);
    cast(&mut g, spell, None);
    resolve(&mut g);
    for parity in [ManaValueParity::Even, ManaValueParity::Odd] {
        let mut child = g.clone();
        branch(&mut child, Action::ChooseManaValueParity { parity });
        settle(&mut child);
        for id in [even, other, odd] {
            let removed = (id == odd) == (parity == ManaValueParity::Odd);
            assert_eq!(
                child.object_view(id).zone,
                if removed {
                    Zone::Exile
                } else {
                    Zone::Battlefield
                }
            );
        }
    }
}

const EITHER: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[Instruction::ExileNonlandFromRevealedHandOrGraveyard],
    ),
    ..CardRules::EMPTY
};

#[test]
fn single_pick_from_two_zones_reveals_even_an_all_land_hand() {
    let _fixture = fixture_rules::activate(&[(Card::Divination, &EITHER)]);
    let p = Player::P0;
    for nonland in [false, true] {
        let mut g = scenario(p);
        let land = put(&mut g, p.other(), "Scene of the Crime", Zone::Hand);
        let hand = nonland.then(|| put(&mut g, p.other(), "Shock", Zone::Hand));
        let grave = put(&mut g, p.other(), "Negate", Zone::Graveyard);
        let spell = put(&mut g, p, "Divination", Zone::Hand);
        cast(&mut g, spell, Some(Target::Player(p.other())));
        assert!(!g.observe(p).known_hand.contains(&g.object_ref(land)));
        resolve(&mut g);
        let candidates = hand
            .into_iter()
            .chain([grave])
            .map(|card| g.object_ref(card))
            .collect::<Vec<_>>();
        for viewer in [p, p.other()] {
            let view = g.observe(viewer);
            assert!(view.known_hand.contains(&g.object_ref(land)));
            let choice = view.hand_choice.unwrap();
            assert_eq!(choice.candidates, candidates);
            assert_eq!(choice.required, 1);
            assert!(!choice.optional);
        }
        for object in [None, Some(g.object_ref(land))] {
            reject(&mut g, Action::ChooseHandCard { object });
        }
        for &chosen in &candidates {
            let mut child = g.clone();
            branch(
                &mut child,
                Action::ChooseHandCard {
                    object: Some(chosen),
                },
            );
            settle(&mut child);
            for &candidate in &candidates {
                assert_eq!(
                    child.object_view(candidate.card).zone == Zone::Exile,
                    candidate == chosen
                );
            }
        }
    }
}

const COUNTER: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SpellTargetsPermanent {
            controller: CastRelation::You,
            kinds: 0,
        }),
        &[Instruction::Counter, Instruction::draw(1)],
    ),
    ..CardRules::EMPTY
};
const BOUNCE: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::permanent(0, TargetRelation::Any)),
        &[Instruction::RETURN_TO_HAND],
    ),
    ..CardRules::EMPTY
};

#[test]
fn spell_targeting_an_ordinary_land_rechecks_its_bound_incarnation() {
    let negate = Card::from_name("Negate").unwrap();
    let _fixture = fixture_rules::activate(&[(Card::Divination, &BOUNCE), (negate, &COUNTER)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let land = put(&mut g, p.other(), "Forest", Zone::Battlefield);
    let spell = put(&mut g, p, "Divination", Zone::Hand);
    let answer = put(&mut g, p.other(), "Negate", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(land)));
    act(&mut g, Action::Pass);
    cast(&mut g, answer, Some(Target::Spell(spell)));
    let mut stale = g.clone();
    stale.move_object(land, Zone::Exile);
    stale.move_object(land, Zone::Battlefield);
    settle(&mut stale);
    assert_eq!(
        stale.state.players[p.other().index()].cards_drawn_this_turn,
        0
    );
    settle(&mut g);
    assert_eq!(g.object_view(land).zone, Zone::Battlefield);
    assert_eq!(g.state.players[p.other().index()].cards_drawn_this_turn, 1);
}

const EXILE_LOSS: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::ExileRememberToughness,
            Instruction::If {
                guard: StepGuard::ControlsPermanentSubtypeAny(&["Human"]),
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::LoseLife(PlayerSet::Controller, AmountValue::MovedCount),
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn exile_freezes_toughness_but_tests_the_subtype_after_departure() {
    let _fixture = fixture_rules::activate(&[(Card::Divination, &EXILE_LOSS)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let human = put(&mut g, p, "Novice Inspector", Zone::Battlefield);
    g.state.objects[human as usize].growth.toughness = 3;
    let old_life = g.state.players[p.index()].life;
    let spell = put(&mut g, p, "Divination", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(human)));
    let mut other = g.clone();
    put(&mut other, p, "Novice Inspector", Zone::Battlefield);
    settle(&mut other);
    assert_eq!(other.state.players[p.index()].life, old_life);
    settle(&mut g);
    assert_eq!(g.object_view(human).zone, Zone::Exile);
    assert_eq!(g.state.players[p.index()].life, old_life - 5);
}

const DISCARD: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::may(1),
            Instruction::DiscardOneReflexiveNonlandManaValue(0),
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::Damage {
            amount: AmountValue::DiscardedCardManaValue,
            mode: DamageMode::Normal,
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn discard_accepts_an_artifact_land_but_only_aims_for_a_nonland() {
    let _fixture = fixture_rules::activate(&[(Card::Divination, &DISCARD)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let land = put(&mut g, p, "Scene of the Crime", Zone::Hand);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    let victim = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, p, "Divination", Zone::Hand);
    cast(&mut g, spell, None);
    resolve(&mut g);
    let mut decline = g.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert_eq!(decline.object_view(land).zone, Zone::Hand);
    act(&mut g, Action::ChooseOptional { accept: true });
    let mut no_trigger = g.clone();
    act(&mut no_trigger, Action::Discard { card: land });
    settle(&mut no_trigger);
    assert_eq!(no_trigger.object_view(land).zone, Zone::Graveyard);
    branch(&mut g, Action::Discard { card: bear });
    aim(&mut g, Target::Card(victim));
    assert_eq!(g.object_view(victim).damage, 0);
    settle(&mut g);
    assert_eq!(g.object_view(victim).damage, 2);
}

const LEGENDARY_COUNTER: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::ABILITY,
            TargetRule::LegendarySpell,
        ])),
        &[Instruction::Counter],
    ),
    ..CardRules::EMPTY
};

const COPY_SPELL: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[Instruction::CopyTargetSpell {
            group: 0,
            retarget: false,
            exceptions: CopyExceptions::NONE,
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn legendary_stack_target_checks_the_actual_spell_or_ability() {
    let negate = Card::from_name("Negate").unwrap();
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(negate, &LEGENDARY_COUNTER), (opt, &COPY_SPELL)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let legendary = put(&mut game, p, "The Irencrag", Zone::Hand);
    let ordinary = put(&mut game, p, "Brineborn Cutthroat", Zone::Hand);
    let source = put(&mut game, p, "Spectral Sailor", Zone::Battlefield);
    let copy = spawn(&mut game, p, opt, Zone::Hand);
    let counter = spawn(&mut game, p.other(), negate, Zone::Hand);
    cast(&mut game, legendary, None);
    cast(&mut game, ordinary, None);
    cast(&mut game, copy, Some(Target::Spell(legendary)));
    resolve(&mut game);
    let copied = game.state.stack.last().unwrap().id;
    assert!(game.state.stack.last().unwrap().is_copy);

    act(
        &mut game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    let ability = game.state.stack.last().unwrap().id;
    act(&mut game, Action::Pass);
    act(&mut game, Action::AnnounceCast { card: counter });
    let pick = |target| Action::ChooseTarget { target };
    reject(&mut game, pick(Target::Spell(ordinary)));

    for target in [
        Target::Spell(legendary),
        Target::Stack(copied),
        Target::Stack(ability),
    ] {
        let mut child = game.clone();
        branch(&mut child, pick(target));
        pay(&mut child);
        let draws_before = child.state.players[p.index()].cards_drawn_this_turn;
        resolve(&mut child);
        assert_eq!(child.state.stack.len(), 3);
        let surviving = child
            .state
            .stack
            .iter()
            .map(|item| item.id)
            .collect::<Vec<_>>();
        match target {
            Target::Spell(_) => assert_eq!(child.object_view(legendary).zone, Zone::Graveyard),
            Target::Stack(id) => assert!(!surviving.contains(&id)),
            _ => unreachable!(),
        }
        assert_eq!(
            child.state.players[p.index()].cards_drawn_this_turn,
            draws_before
        );
    }
}

const PLAYER_COUNTER: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::SpellTargetsPlayer(CastRelation::You)),
        program: &[Instruction::Counter],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

const TWO_TARGETS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::CREATURE),
            TargetSpec::one(TargetRule::PLAYER),
        ]),
        &[Instruction::damage(2)],
    ),
    ..CardRules::EMPTY
};

#[test]
fn spell_targeting_you_rechecks_the_live_player_binding() {
    let helix = Card::from_name("Lightning Helix").unwrap();
    let bear_cub = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(bear_cub, &PLAYER_COUNTER), (helix, &TWO_TARGETS)]);
    let p = Player::P0;
    let opponent = p.other();
    let mut game = scenario(opponent);
    let source = spawn(&mut game, p, bear_cub, Zone::Battlefield);
    let other_creature = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let miss = put(&mut game, opponent, "Shock", Zone::Hand);
    let hit = put(&mut game, opponent, "Shock", Zone::Hand);
    let two = spawn(&mut game, opponent, helix, Zone::Hand);
    let retarget = put(&mut game, p, "Bolt Bend", Zone::Hand);
    cast(&mut game, miss, Some(Target::Player(opponent)));
    announce(
        &mut game,
        two,
        &[Target::Card(other_creature), Target::Player(p)],
    );
    cast(&mut game, hit, Some(Target::Player(p)));
    act(&mut game, Action::Pass);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    let pick = |card| Action::ChooseTarget {
        target: Target::Spell(card),
    };
    reject(&mut game, pick(miss));

    let mut multiple_targets = game.clone();
    branch(&mut multiple_targets, pick(two));
    if matches!(multiple_targets.state.pending, Pending::PayCosts { .. }) {
        pay(&mut multiple_targets);
    }
    resolve(&mut multiple_targets);
    assert_eq!(multiple_targets.object_view(two).zone, Zone::Graveyard);

    branch(&mut game, pick(hit));
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    cast(&mut game, retarget, Some(Target::Spell(hit)));
    resolve(&mut game);
    act(
        &mut game,
        Action::SetStackTarget {
            index: 0,
            target: Target::Player(opponent),
        },
    );
    act(&mut game, Action::FinishStackTargets);
    resolve(&mut game);
    assert_eq!(game.object_view(hit).zone, Zone::Stack);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
}
