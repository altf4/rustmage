//! Cast observers retain exact targets, declarations, and copiable values.
mod support;

use rustmage::Card;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::cards::*;
use rustmage_core::engine::*;
use support::*;

const IVY_TRIGGER: TriggeredAbility = TriggeredAbility {
    condition: TriggerCondition::SpellCast {
        relation: CastRelation::Any,
        filter: CastFilter::OnlyTargeted {
            filter: &CastFilter::Any,
            target: CastTarget::Permanent {
                kinds: 1,
                relation: CastRelation::Any,
                other: true,
            },
        },
        ordinal: None,
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::MayCopyCastSpellTargetingSource],
};

const IVY: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[IVY_TRIGGER],
    ..CardRules::EMPTY
};

const IVY_WITH_TARGET_WATCH: CardRules = CardRules {
    triggers: &[
        IVY_TRIGGER,
        TriggeredAbility {
            condition: TriggerCondition::ControlledCreatureTargetedBySpell,
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
        },
    ],
    ..IVY
};

const DUPLIMANCY: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::OnlyTargeted {
                filter: &CastFilter::Any,
                target: CastTarget::Permanent {
                    kinds: 1 | 16,
                    relation: CastRelation::You,
                    other: false,
                },
            },
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateCopyOfCastTarget(CopyExceptions {
            remove_legendary: true,
            ..CopyExceptions::NONE
        })],
    }],
    ..CardRules::EMPTY
};

const CREATURE: TargetSpec = TargetSpec::one(TargetRule::Creature);
const CHOSEN_TWICE: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "No targets",
            targets: TargetPlan::NONE,
            program: &[],
        },
        SpellMode {
            text: "Two target occurrences",
            targets: TargetPlan::Groups(&[CREATURE, CREATURE]),
            program: &[Instruction::Draw(PlayerSet::Controller, 1)],
        },
    ]),
    extras: &CardExtras {
        x_symbols: 1,
        independent_kicker_costs: Some([
            ManaCost {
                colored: [0; 6],
                generic: 1,
            },
            ManaCost {
                colored: [0; 6],
                generic: 2,
            },
        ]),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const BOUNDED: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::ManaValueAtMost {
            base: &TargetRule::Creature,
            amount: AmountValue::ChosenX,
            maximum: None,
        })),
        &[Instruction::Draw(PlayerSet::Controller, 1)],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const REDIRECT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::SingleTargetStackObject)),
        &[Instruction::ChangeSingleStackTarget],
    ),
    ..CardRules::EMPTY
};

fn match_target(game: &mut Game, target: CardId) {
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
}

fn stack_triggers(game: &Game, source: CardId) -> usize {
    game.state
        .pending_triggers
        .iter()
        .chain(game.state.ordering_triggers.iter())
        .chain(game.state.stack.iter())
        .filter(|item| {
            matches!(item.kind, StackKind::TriggeredAbility { .. })
                && item.source.is_some_and(|s| s.id == source)
        })
        .count()
}

fn reach_optional(game: &mut Game) {
    for _ in 0..32 {
        if matches!(game.state.pending, Pending::EffectOptional { .. }) {
            return;
        }
        choose(game, |action| {
            matches!(action, Action::Pass | Action::PutTrigger { .. })
        });
    }
    panic!("copy choice never became available");
}

fn tokens_of(game: &Game, card: Card, player: Player) -> Vec<ObjectView> {
    game.observe(player)
        .objects
        .into_iter()
        .filter(|object| {
            object.zone == Zone::Battlefield && object.card == card && object.is_token()
        })
        .collect()
}

#[test]
fn forced_copy_keeps_modes_x_kicker_and_each_slot_after_the_original_is_countered() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &IVY_WITH_TARGET_WATCH),
        (opt, &CHOSEN_TWICE),
    ]);
    let caster = Player::P1;
    let controller = caster.other();
    let mut game = scenario(caster);
    let ivy = put(&mut game, controller, "Grizzly Bears", Zone::Battlefield);
    let victim = put(&mut game, caster, "Bear Cub", Zone::Battlefield);
    let spell = spawn(&mut game, caster, opt, Zone::Hand);
    let cancel = put(&mut game, controller, "Cancel", Zone::Hand);

    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, Action::ChooseMode { mode: 1 });
    act(&mut game, Action::ChooseX { value: 3 });
    act(&mut game, Action::ChooseKickerCosts { slots: 3 });
    match_target(&mut game, victim);
    match_target(&mut game, victim);
    assert_eq!(stack_triggers(&game, ivy), 0);
    pay(&mut game);
    assert_eq!(stack_triggers(&game, ivy), 1);
    game.move_object(victim, Zone::Exile);

    if game.actor() != Some(controller) {
        act(&mut game, Action::Pass);
    }
    cast(&mut game, cancel, Some(Target::Spell(spell)));
    reach_optional(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);

    let choose_copy = Action::ChooseOptional { accept: true };
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == choose_copy)
        .unwrap();
    let saved = game.snapshot();
    let mut indexed = game.clone();
    indexed
        .apply_index(controller, game.revision(), index)
        .unwrap();
    let mut declined = game.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    assert!(!declined.state.stack.iter().any(|item| item.is_copy));
    act(&mut game, choose_copy);
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&saved).unwrap();

    let copy = game
        .state
        .stack
        .iter()
        .find(|item| item.kind == StackKind::Spell && item.is_copy)
        .unwrap();
    assert_eq!(copy.controller, controller);
    assert_eq!(copy.mode, Some(1));
    assert_eq!(copy.x, Some(3));
    assert_eq!(copy.cast.unwrap().kicker_slots, Some(3));
    assert_eq!(copy.cast.unwrap().payment, [0; 6]);
    assert_eq!(copy.targets.len(), 2);
    let ivy_ref = game.object_ref(ivy);
    for (index, target) in copy.targets.iter().enumerate() {
        assert_eq!(target.group, index as u16);
        assert_eq!(target.target, Target::Card(ivy));
        assert_eq!(target.object, Some(ivy_ref));
    }
    assert_eq!(
        stack_triggers(&game, ivy),
        1,
        "the new spell targets Ivy once"
    );
    settle(&mut game);
    assert_eq!(game.state.players[controller.index()].life, 21);
    assert_eq!(
        game.state.players[controller.index()].spells_cast_this_turn,
        1
    );
}

#[test]
fn forced_target_must_be_legal_for_the_copied_x_and_same_source_incarnation() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &IVY), (opt, &BOUNDED)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let ivy = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let victim = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let spell = spawn(&mut game, player, opt, Zone::Hand);
    let choose_x = |game: &mut Game, value| {
        act(game, Action::AnnounceCast { card: spell });
        act(game, Action::ChooseX { value });
        match_target(game, victim);
        pay(game);
    };

    let mut too_small = game.clone();
    choose_x(&mut too_small, 2);
    assert_eq!(stack_triggers(&too_small, ivy), 1);
    settle(&mut too_small);
    assert_eq!(
        too_small.state.players[player.index()].spells_cast_this_turn,
        1
    );

    choose_x(&mut game, 4);
    let mut protected = game.clone();
    protected.state.objects[ivy as usize].gained_keywords = Keywords::PROTECTION_BLUE;
    settle(&mut protected);

    let mut bounced = game.clone();
    let original = bounced.object_ref(ivy);
    bounced.move_object(ivy, Zone::Exile);
    bounced.move_object(ivy, Zone::Battlefield);
    assert_ne!(bounced.object_ref(ivy), original);
    settle(&mut bounced);

    reach_optional(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert!(game.state.stack.iter().any(|item| item.is_copy));
    settle(&mut game);
}

#[test]
fn copied_aura_attaches_as_a_token_and_distinct_targets_do_not_qualify() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &IVY), (opt, &CHOSEN_TWICE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let ivy = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let original_target = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let another = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let mut different = game.clone();
    let spell = spawn(&mut different, player, opt, Zone::Hand);
    act(&mut different, Action::AnnounceCast { card: spell });
    act(&mut different, Action::ChooseMode { mode: 1 });
    act(&mut different, Action::ChooseX { value: 0 });
    act(&mut different, Action::ChooseKickerCosts { slots: 0 });
    match_target(&mut different, original_target);
    match_target(&mut different, another);
    pay(&mut different);
    assert_eq!(stack_triggers(&different, ivy), 0);

    let mut self_target = game.clone();
    let spell = put(&mut self_target, player, "Giant Growth", Zone::Hand);
    cast(&mut self_target, spell, Some(Target::Card(ivy)));
    assert_eq!(stack_triggers(&self_target, ivy), 0);

    let aura = put(&mut game, player, "Pacifism", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(original_target)));
    reach_optional(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    settle(&mut game);
    let tokens = tokens_of(&game, Card::from_name("Pacifism").unwrap(), player);
    assert_eq!(tokens.len(), 1);
    assert_eq!(tokens[0].attached_to, Some(game.object_ref(ivy)));
    assert_eq!(
        game.object_view(aura).attached_to,
        Some(game.object_ref(original_target))
    );
}

#[test]
fn token_copy_tracks_original_exact_recipient_and_its_latest_copiable_values() {
    let enchantment = Card::from_name("Ghost Vacuum").unwrap();
    let legendary = Card::from_name("Kellan, Planar Trailblazer").unwrap();
    let _rules = fixture_rules::activate(&[(enchantment, &DUPLIMANCY), (Card::Shock, &REDIRECT)]);
    let controller = Player::P0;
    let mut game = scenario(controller);
    let provider = spawn(&mut game, controller, enchantment, Zone::Battlefield);
    let recipient = put(&mut game, controller, "Bear Cub", Zone::Battlefield);
    let replacement = put(&mut game, controller, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut game, controller.other(), "Bear Cub", Zone::Battlefield);
    let spell = put(&mut game, controller, "Giant Growth", Zone::Hand);
    let redirect = put(&mut game, controller, "Shock", Zone::Hand);
    let mut rejected = game.clone();
    cast(&mut rejected, spell, Some(Target::Card(enemy)));
    assert_eq!(stack_triggers(&rejected, provider), 0);

    cast(&mut game, spell, Some(Target::Card(recipient)));
    assert_eq!(stack_triggers(&game, provider), 1);
    cast(&mut game, redirect, Some(Target::Spell(spell)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(
        &mut game,
        Action::SetStackTarget {
            index: 0,
            target: Target::Card(replacement),
        },
    );
    act(&mut game, Action::FinishStackTargets);

    let exact = game.object_ref(recipient);
    game.apply_temporary_copy(exact, CopyRecipe::new(legendary), CopyDeadline::EndOfTurn);
    for departed in [false, true] {
        let mut branch = game.clone();
        if departed {
            branch.move_object(recipient, Zone::Exile);
            branch.move_object(recipient, Zone::Battlefield);
            assert_ne!(branch.object_ref(recipient), exact);
        }
        settle(&mut branch);
        let tokens = tokens_of(&branch, legendary, controller);
        assert_eq!(tokens.len(), 1);
        assert!(!tokens[0].is_legendary());
        assert!(tokens_of(&branch, Card::HillGiant, controller).is_empty());
    }
}

#[test]
fn a_phased_original_target_uses_the_copiable_values_it_had_just_before_phasing() {
    let enchantment = Card::from_name("Impact Tremors").unwrap();
    let walker = Card::from_name("Dog Walker").unwrap();
    let _rules = fixture_rules::activate(&[(enchantment, &DUPLIMANCY)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let observer = spawn(&mut game, player, enchantment, Zone::Battlefield);
    put(&mut game, player, "High Fae Trickster", Zone::Battlefield);

    let physical = put(&mut game, player, "Dog Walker", Zone::Hand);
    let hidden = announce_hand_disguise(&mut game, physical).card;
    pay(&mut game);
    settle(&mut game);
    let exact = game.object_ref(hidden);
    assert!(game.is_face_down(exact));
    assert_eq!(stats(&game, hidden), (2, 2));

    let growth = put(&mut game, player, "Giant Growth", Zone::Hand);
    cast(&mut game, growth, Some(Target::Card(hidden)));
    assert_eq!(stack_triggers(&game, observer), 1);
    choose(
        &mut game,
        |action| matches!(action, Action::BeginFaceUp { object, .. } if *object == exact),
    );
    choose(&mut game, |action| {
        matches!(action, Action::PayFaceUp { .. })
    });
    assert_eq!(game.object_ref(hidden), exact);
    assert_eq!(game.object_view(hidden).card, walker);
    assert_eq!(stats(&game, hidden), (3, 1));

    let city = put(
        &mut game,
        player,
        "The City on the Edge of Forever",
        Zone::Hand,
    );
    cast(&mut game, city, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert!(game.on_battlefield(city));
    assert!(game.on_battlefield(hidden));

    act(&mut game, Action::Pass);
    let checkpoint = game.snapshot();
    let mut indexed = game.clone();
    let pass = indexed
        .legal_actions()
        .iter()
        .position(|a| *a == Action::Pass)
        .unwrap();
    indexed
        .apply_index(player.other(), indexed.revision(), pass)
        .unwrap();
    act(&mut game, Action::Pass);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.object_view(hidden).zone, Zone::PhasedOut);
    assert_eq!(game.object_ref(hidden), exact);
    indexed.restore(&checkpoint).unwrap();
    assert!(indexed.on_battlefield(hidden));

    settle(&mut game);
    let copies = tokens_of(&game, walker, player);
    assert_eq!(copies.len(), 1);
    assert_eq!((copies[0].power, copies[0].toughness), (3, 1));
    assert!(copies[0].keywords.contains(Keywords::VIGILANCE));
    assert_eq!(game.object_view(hidden).zone, Zone::PhasedOut);
    assert_eq!(game.object_ref(hidden), exact);
}
