//! Public face-down causes, private identities, and their exact payment routes.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const PRINTED: ManaCost = ManaCost {
    colored: [0, 1, 0, 0, 0, 0],
    generic: 1,
};
const DISGUISE: ManaCost = ManaCost {
    colored: [0, 1, 0, 0, 0, 0],
    generic: 5,
};
const CLOAK_OPPOSING_TOP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CloakLibraryTop(PlayerSet::Opponent)],
    ),
    ..CardRules::EMPTY
};
const REMOVE_ABILITIES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
        &[Instruction::RemoveTargetAbilitiesUntilEndOfTurn],
    ),
    ..CardRules::EMPTY
};
const CLOAK_AND_ATTACH: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::CaptureEntryResult,
            Instruction::CloakLibraryTop(PlayerSet::Controller),
            Instruction::AttachSourceTo(AttachmentRecipient::EntryResult),
        ],
    }],
    ..CardRules::EMPTY
};

fn turn_up(object: ObjectRef, cost: ManaCost) -> Action {
    Action::BeginFaceUp { object, cost }
}

#[test]
fn disguise_only_allows_disguise_payment_and_keeps_the_incarnation() {
    for player in [Player::P0, Player::P1] {
        let smuggler = Card::from_name("Bubble Smuggler").unwrap();
        let mut game = scenario(player);
        let hidden = spawn(&mut game, player, smuggler, Zone::Hand);
        let hidden = announce_hand_disguise(&mut game, hidden).card;
        pay(&mut game);
        let spells = game.observe(player.other()).face_down_spells;
        assert_eq!(spells.len(), 1);
        assert_eq!(spells[0].cause, FaceDownCause::Disguise);
        assert_eq!(spells[0].underlying, None);
        settle(&mut game);

        let object = game.object_ref(hidden);
        let opponents_view = game.observe(player.other()).face_down_permanents;
        assert_eq!(opponents_view[0].cause, FaceDownCause::Disguise);
        assert_eq!(opponents_view[0].underlying, None);
        assert_eq!(stats(&game, hidden), (2, 2));
        reject(&mut game, turn_up(object, PRINTED));

        let snapshot = game.snapshot();
        let action = turn_up(object, DISGUISE);
        let index = game
            .legal_actions()
            .iter()
            .position(|candidate| *candidate == action)
            .expect("disguise cost");
        let mut indexed = game.clone();
        act(&mut game, action);
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        assert_eq!(indexed.snapshot(), game.snapshot());
        assert_eq!(
            game.observe(player.other()).face_down_permanents[0].underlying,
            Some(smuggler)
        );

        choose(&mut game, |action| {
            matches!(action, Action::PayFaceUp { .. })
        });
        assert_eq!(game.object_ref(hidden), object);
        assert_eq!(game.object_view(hidden).card, smuggler);
        assert_eq!(stats(&game, hidden), (6, 5));
        assert!(!game.is_face_down(object));

        indexed.restore(&snapshot).unwrap();
        assert!(indexed.is_face_down(object));
        assert_eq!(
            indexed.observe(player.other()).face_down_permanents[0].underlying,
            None
        );
    }
}

#[test]
fn manifest_and_cloak_exclude_cast_only_prices_when_turning_face_up() {
    let player = Player::P0;
    for name in [
        "Emptiness",
        "Catharsis",
        "Deceit",
        "Vibrance",
        "Wistfulness",
        "Aethersnipe",
        "Dawnfluke",
        "Faultgrinder",
        "Ingot Chewer",
        "Inner-Flame Acolyte",
        "Mournwhelk",
        "Mulldrifter",
        "Offalsnout",
        "Soul of Migration",
        "Spitebellows",
        "Walker of the Grove",
        "Wavesifter",
        "Wispmare",
        "Kinsbaile Aspirant",
        "Lys Alana Dignitary",
        "Mudbutton Cursetosser",
        "Silvergill Mentor",
        "Soulbright Seeker",
        "Soaring Stoneglider",
        "Morkrut Behemoth",
    ] {
        let card = Card::from_name(name).unwrap();
        let printed = mana_symbols::printed_cost(card.info().mana_cost)
            .unwrap()
            .options;
        for (spell, cause) in [
            ("Soul Summons", FaceDownCause::Manifest),
            ("Cryptic Coat", FaceDownCause::Cloak),
        ] {
            let mut game = scenario(player);
            let hidden = spawn(&mut game, player, card, Zone::Library);
            let source = put(&mut game, player, spell, Zone::Hand);
            cast(&mut game, source, None);
            settle(&mut game);
            let object = game.object_ref(hidden);
            game.state.players[player.index()].mana = [8; 6];
            let public = game.observe(player.other()).face_down_permanents;
            assert_eq!(public[0].cause, cause);
            assert_eq!(public[0].underlying, None);
            let offered: Vec<_> = game
                .legal_actions()
                .into_iter()
                .filter_map(|a| match a {
                    Action::BeginFaceUp { object: id, cost } if id == object => Some(cost),
                    _ => None,
                })
                .collect();
            assert_eq!(offered.len(), printed.len(), "{spell}: {name} {offered:?}");
            for cost in card.cost_options().filter(|cost| !printed.contains(cost)) {
                reject(&mut game, turn_up(object, cost));
            }
            for &cost in &printed {
                assert!(offered.contains(&cost), "{spell}: {name} {cost:?}");
                let mut branch = game.clone();
                let mut payment = cost.colored;
                payment[5] += cost.generic;
                branch.state.players[player.index()].mana = payment;
                act(&mut branch, turn_up(object, cost));
                act(&mut branch, Action::PayFaceUp { payment });
                assert_eq!(branch.state.players[player.index()].mana, [0; 6]);
                assert_eq!(branch.object_ref(hidden), object);
                assert_eq!(branch.object_view(hidden).card, card);
                assert!(!branch.is_face_down(object));
            }
        }
    }
}

#[test]
fn cloak_keeps_opponent_owned_identity_private_and_allows_either_payment() {
    let spell = Card::from_name("Opt").unwrap();
    let remove = Card::from_name("Shock").unwrap();
    let _scope =
        fixture_rules::activate(&[(spell, &CLOAK_OPPOSING_TOP), (remove, &REMOVE_ABILITIES)]);
    let smuggler = Card::from_name("Bubble Smuggler").unwrap();
    let player = Player::P1;
    let mut game = scenario(player);
    let hidden = spawn(&mut game, player.other(), smuggler, Zone::Library);
    let opt = spawn(&mut game, player, spell, Zone::Hand);
    cast(&mut game, opt, None);
    settle(&mut game);

    let object = game.object_ref(hidden);
    let view = game.object_view(hidden);
    assert_eq!(view.controller, player);
    assert_eq!(view.owner, player.other());
    assert_eq!(view.kinds, 1);
    assert_eq!(view.colors, 0);
    assert_eq!(view.name, "");
    assert_eq!(stats(&game, hidden), (2, 2));
    let public = game.observe(player.other());
    assert_eq!(public.face_down_permanents[0].cause, FaceDownCause::Cloak);
    assert_eq!(public.face_down_permanents[0].underlying, None);
    assert!(public.last_manifest_dread.is_none());
    assert_eq!(
        game.observe(player).face_down_permanents[0].underlying,
        Some(smuggler)
    );
    assert!(game.legal_actions().contains(&turn_up(object, DISGUISE)));
    assert!(game.legal_actions().contains(&turn_up(object, PRINTED)));

    let mut ward = game.clone();
    act(&mut ward, Action::Pass);
    let opposing_spell = spawn(&mut ward, player.other(), remove, Zone::Hand);
    cast(&mut ward, opposing_spell, Some(Target::Card(hidden)));
    for _ in 0..8 {
        if ward
            .legal_actions()
            .contains(&Action::DeclineResolutionMana)
        {
            break;
        }
        act(&mut ward, Action::Pass);
    }
    assert_eq!(
        ward.state.pending,
        Pending::ResolutionMana {
            player: player.other()
        }
    );
    act(&mut ward, Action::DeclineResolutionMana);
    settle(&mut ward);
    assert_eq!(ward.object_view(opposing_spell).zone, Zone::Graveyard);
    assert!(ward.is_face_down(object));

    let remove = spawn(&mut game, player, remove, Zone::Hand);
    cast(&mut game, remove, Some(Target::Card(hidden)));
    settle(&mut game);
    reject(&mut game, turn_up(object, DISGUISE));
    act(&mut game, turn_up(object, PRINTED));
    choose(&mut game, |action| {
        matches!(action, Action::PayFaceUp { .. })
    });
    assert_eq!(game.object_ref(hidden), object);
    assert_eq!(game.object_view(hidden).card, smuggler);
    assert_eq!(game.counter_count(hidden, CounterKind::PlusOne), 0);
}

#[test]
fn cloak_returns_the_exact_successful_entry_to_its_equipment_continuation() {
    let equipment = Card::from_name("Short Bow").unwrap();
    let _scope = fixture_rules::activate(&[(equipment, &CLOAK_AND_ATTACH)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let hidden = put(&mut game, player, "Shock", Zone::Library);
    let bow = spawn(&mut game, player, equipment, Zone::Hand);
    cast(&mut game, bow, None);
    settle(&mut game);

    let object = game.object_ref(hidden);
    assert!(game.is_face_down(object));
    assert_eq!(game.object_view(bow).attached_to, Some(object));
    assert!(
        game.observe(player.other()).face_down_permanents[0]
            .underlying
            .is_none()
    );
    assert!(!game.legal_actions().iter().any(
        |action| matches!(action, Action::BeginFaceUp { object: candidate, .. } if *candidate == object)
    ));

    let mut empty = scenario(player);
    for id in empty.state.players[player.index()].library.clone() {
        empty.move_object(id, Zone::Exile);
    }
    let bow = spawn(&mut empty, player, equipment, Zone::Hand);
    cast(&mut empty, bow, None);
    settle(&mut empty);
    assert_eq!(empty.object_view(bow).attached_to, None);
    assert!(empty.observe(player).face_down_permanents.is_empty());
}

const VARIABLE_DISGUISE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfTurnedFaceUp,
        targets: TargetPlan::NONE,
        program: &[Instruction::PutCounters {
            subject: Subject::Source,
            kind: CounterKind::PlusOne,
            amount: AmountValue::ChosenX,
        }],
    }],
    extras: &CardExtras {
        disguise: Some(DisguiseSpec {
            mana: PRINTED,
            alternatives: &[],
            modifier: DisguiseCostModifier::X(std::num::NonZeroU8::MIN),
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const MIXED_DISGUISE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        disguise: Some(DisguiseSpec {
            mana: ManaCost {
                colored: [0, 0, 2, 0, 0, 0],
                generic: 4,
            },
            alternatives: &[
                ManaCost {
                    colored: [0, 0, 1, 0, 1, 0],
                    generic: 4,
                },
                ManaCost {
                    colored: [0, 0, 0, 0, 2, 0],
                    generic: 4,
                },
            ],
            modifier: DisguiseCostModifier::GenericReduction(StatValue::Count(
                CountFilter::in_your_graveyard(12),
            )),
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn variable_disguise_locks_the_chosen_value_and_binds_it_to_the_turn_up_trigger() {
    let bear = Card::from_name("Grizzly Bears").unwrap();
    let _scope = fixture_rules::activate(&[(bear, &VARIABLE_DISGUISE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let hidden = spawn(&mut game, player, bear, Zone::Hand);
    let hidden = announce_hand_disguise(&mut game, hidden).card;
    pay(&mut game);
    settle(&mut game);

    let object = game.object_ref(hidden);
    act(
        &mut game,
        Action::BeginFaceUpX {
            object,
            cost: PRINTED,
            x_symbols: std::num::NonZeroU8::MIN,
        },
    );
    let domain = game.x_choice().expect("disguise X choice");
    assert_eq!(domain.card, object);
    assert!(domain.contains(3));
    assert!(
        !game
            .legal_actions()
            .iter()
            .any(|action| matches!(action, Action::PayFaceUp { .. }))
    );
    reject(
        &mut game,
        Action::PayFaceUp {
            payment: [0, 2, 0, 0, 0, 0],
        },
    );
    reject(&mut game, Action::ChooseX { value: u32::MAX });
    let before = game.snapshot();
    let mut branch = game.clone();
    act(&mut branch, Action::AbortFaceUpPayment);
    assert!(branch.is_face_down(object));
    assert_eq!(
        branch.observe(player.other()).face_down_permanents[0].underlying,
        Some(bear)
    );

    act(&mut game, Action::ChooseX { value: 3 });
    let payment = game.face_up_payment().unwrap();
    assert_eq!(payment.cost.generic, 4);
    assert_eq!(payment.x, Some(3));
    choose(&mut game, |action| {
        matches!(action, Action::PayFaceUp { .. })
    });
    settle(&mut game);
    assert_eq!(game.counter_count(hidden, CounterKind::PlusOne), 3);

    branch.restore(&before).unwrap();
    act(&mut branch, Action::ChooseX { value: 0 });
    choose(&mut branch, |action| {
        matches!(action, Action::PayFaceUp { .. })
    });
    settle(&mut branch);
    assert_eq!(branch.counter_count(hidden, CounterKind::PlusOne), 0);
    assert_eq!(game.counter_count(hidden, CounterKind::PlusOne), 3);
}

#[test]
fn disguise_hybrid_payment_uses_the_live_count_of_qualifying_graveyard_cards() {
    let bear = Card::from_name("Grizzly Bears").unwrap();
    let _scope = fixture_rules::activate(&[(bear, &MIXED_DISGUISE)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let hidden = spawn(&mut game, player, bear, Zone::Hand);
    let hidden = announce_hand_disguise(&mut game, hidden).card;
    pay(&mut game);
    settle(&mut game);
    let object = game.object_ref(hidden);

    put(&mut game, player, "Shock", Zone::Graveyard);
    let second = put(&mut game, player, "Opt", Zone::Graveyard);
    put(&mut game, player, "Forest", Zone::Graveyard);
    put(&mut game, player.other(), "Shock", Zone::Graveyard);
    game.state.players[player.index()].mana = [0, 0, 1, 0, 1, 2];
    let mixed = ManaCost {
        colored: [0, 0, 1, 0, 1, 0],
        generic: 2,
    };
    let options: Vec<_> = game
        .legal_actions()
        .into_iter()
        .filter(|action| matches!(action, Action::BeginFaceUp { .. }))
        .collect();
    assert_eq!(options, vec![turn_up(object, mixed)]);

    let mut no_discount = game.clone();
    no_discount.move_object(second, Zone::Exile);
    reject(&mut no_discount, turn_up(object, mixed));
    act(&mut game, turn_up(object, mixed));
    choose(&mut game, |action| {
        matches!(action, Action::PayFaceUp { .. })
    });
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    assert!(!game.is_face_down(object));
}

const TURN_UP_WATCH: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::OpponentFaceUpProhibitedOnOwnTurn],
}];
const WATCHDOG: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: TURN_UP_WATCH,
    ..CardRules::EMPTY
};
const FORCE_TURN_UP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
        &[Instruction::TurnTargetFaceUp],
    ),
    ..CardRules::EMPTY
};

#[test]
fn live_own_turn_prohibition_applies_to_effects_and_paid_turn_up() {
    let bear = Card::from_name("Grizzly Bears").unwrap();
    let shock = Card::from_name("Shock").unwrap();
    let _scope = fixture_rules::activate(&[(bear, &WATCHDOG), (shock, &FORCE_TURN_UP)]);
    let smuggler = Card::from_name("Bubble Smuggler").unwrap();
    let player = Player::P0;
    let mut game = scenario(player);
    let provider = spawn(&mut game, player.other(), bear, Zone::Battlefield);
    let hidden = spawn(&mut game, player, smuggler, Zone::Hand);
    let hidden = announce_hand_disguise(&mut game, hidden).card;
    pay(&mut game);
    settle(&mut game);
    let object = game.object_ref(hidden);
    assert!(game.legal_actions().contains(&turn_up(object, DISGUISE)));

    game.state.active = player.other();
    game.state.priority = player;
    reject(&mut game, turn_up(object, DISGUISE));
    let spell = spawn(&mut game, player, shock, Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(hidden)));
    settle(&mut game);
    assert!(game.is_face_down(object));
    assert_eq!(
        game.observe(player.other()).face_down_permanents[0].underlying,
        None
    );

    game.move_object(provider, Zone::Graveyard);
    game.state.priority = player;
    assert!(game.legal_actions().contains(&turn_up(object, DISGUISE)));
}

#[test]
fn paying_copied_disguise_on_a_cloaked_instant_reveals_it_without_turning_it_up() {
    let spell = Card::from_name("Opt").unwrap();
    let _scope = fixture_rules::activate(&[(spell, &CLOAK_OPPOSING_TOP)]);
    let shock = Card::from_name("Shock").unwrap();
    let smuggler = Card::from_name("Bubble Smuggler").unwrap();
    let player = Player::P0;
    let mut game = scenario(player);
    let hidden = spawn(&mut game, player.other(), shock, Zone::Library);
    let cloak = spawn(&mut game, player, spell, Zone::Hand);
    cast(&mut game, cloak, None);
    settle(&mut game);

    let donor = spawn(&mut game, player, smuggler, Zone::Battlefield);
    let copy = put(&mut game, player, "Fleeting Reflection", Zone::Hand);
    announce(
        &mut game,
        copy,
        &[Target::Card(hidden), Target::Card(donor)],
    );
    settle(&mut game);

    let object = game.object_ref(hidden);
    assert!(game.is_face_down(object));
    let before = game.state.players[player.index()]
        .mana
        .into_iter()
        .sum::<u32>();
    act(&mut game, turn_up(object, DISGUISE));
    choose(&mut game, |action| {
        matches!(action, Action::PayFaceUp { .. })
    });
    assert_eq!(game.object_ref(hidden), object);
    assert!(game.is_face_down(object));
    assert_eq!(
        game.observe(player.other()).face_down_permanents[0].underlying,
        Some(shock)
    );
    assert_eq!(game.counter_count(hidden, CounterKind::PlusOne), 0);
    assert_eq!(
        game.state.players[player.index()]
            .mana
            .into_iter()
            .sum::<u32>(),
        before - 6
    );
    assert!(game.state.stack.is_empty());
}

const OTHER_CREATURES: StatValue = StatValue::Count(CountFilter {
    other: true,
    ..CountFilter::controlled(1)
});
const WARDEN: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    extras: &CardExtras {
        disguise_cost: Some(DISGUISE),
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::Stat(OTHER_CREATURES),
        }],
        as_turned_face_up_counters: &[(
            CounterKind::PlusOne,
            TurnUpCounterAmount::Stat(OTHER_CREATURES),
        )],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const PERFORMER: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfOrControlledCreatureTurnedFaceUp,
        targets: TargetPlan::NONE,
        program: &[Instruction::DamageByObject {
            actor: DamageActor::EventPower,
            players: Some(PlayerSet::Opponent),
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn turn_up_replacement_precedes_the_trigger_and_departure_keeps_the_damage_actor() {
    let warden = Card::from_name("Grizzly Bears").unwrap();
    let performer = Card::from_name("Bear Cub").unwrap();
    let _scope = fixture_rules::activate(&[(warden, &WARDEN), (performer, &PERFORMER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    spawn(&mut game, player, performer, Zone::Battlefield);
    let hidden = spawn(&mut game, player, warden, Zone::Hand);
    let hidden = announce_hand_disguise(&mut game, hidden).card;
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(hidden, CounterKind::PlusOne), 0);

    put(&mut game, player, "Healer's Hawk", Zone::Battlefield);
    put(
        &mut game,
        player.other(),
        "Healer's Hawk",
        Zone::Battlefield,
    );
    let object = game.object_ref(hidden);
    act(&mut game, turn_up(object, DISGUISE));
    choose(&mut game, |action| {
        matches!(action, Action::PayFaceUp { .. })
    });
    assert_eq!(game.counter_count(hidden, CounterKind::PlusOne), 2);
    assert_eq!(game.state.stack.len(), 1);

    let damage = |game: &Game| 20 - game.state.players[player.other().index()].life;
    let mut present = game.clone();
    settle(&mut present);
    assert_eq!(damage(&present), 6);

    let grow = put(&mut game, player, "Giant Growth", Zone::Hand);
    cast(&mut game, grow, Some(Target::Card(hidden)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(stats(&game, hidden), (9, 9));
    let removal = put(&mut game, player, "Murder", Zone::Hand);
    cast(&mut game, removal, Some(Target::Card(hidden)));
    settle(&mut game);
    assert_eq!(game.object_view(hidden).zone, Zone::Graveyard);
    assert_eq!(damage(&game), 9);
}

const ENTRY_TIPSTER: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::FaceDownCreatureEnteredThisTurn,
            event: &TriggerCondition::YOUR_END_STEP,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::PutCounters {
            subject: Subject::Source,
            kind: CounterKind::PlusOne,
            amount: AmountValue::Fixed(1),
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn end_step_observes_earlier_face_down_creature_entry_and_ignores_flip_only() {
    let tipster = Card::from_name("Grizzly Bears").unwrap();
    let _scope = fixture_rules::activate(&[(tipster, &ENTRY_TIPSTER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let smuggler = Card::from_name("Bubble Smuggler").unwrap();
    let hidden = spawn(&mut game, player, smuggler, Zone::Hand);
    let hidden = announce_hand_disguise(&mut game, hidden).card;
    pay(&mut game);
    settle(&mut game);

    let mut flip_only = game.clone();
    flip_only.begin_turn();
    flip_only.state.step = Step::Main2;
    flip_only.state.priority = player;
    let hidden_object = game.object_ref(hidden);
    for (branch, expected) in [(&mut game, 1), (&mut flip_only, 0)] {
        // Enter the observer after the face-down creature to test turn history.
        let source = spawn(branch, player, tipster, Zone::Battlefield);
        branch.state.step = Step::Main2;
        branch.state.players[player.index()].mana = [8; 6];
        act(branch, turn_up(hidden_object, DISGUISE));
        choose(branch, |action| matches!(action, Action::PayFaceUp { .. }));
        act(branch, Action::Pass);
        act(branch, Action::Pass);
        assert_eq!(branch.state.step, Step::End);
        settle(branch);
        assert_eq!(branch.counter_count(source, CounterKind::PlusOne), expected);
    }
}

const TEMPORARY_LOOK: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::LookAtOpposingFaceDownCreaturesUntilEndOfTurn],
    ),
    ..CardRules::EMPTY
};
const CLOAK_OWN_TOP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CloakLibraryTop(PlayerSet::Controller)],
    ),
    ..CardRules::EMPTY
};

#[test]
fn temporary_look_remembers_known_creatures_and_expires_before_new_entries() {
    let player = Player::P0;
    let opponent = player.other();
    let look = Card::from_name("Opt").unwrap();
    let cloak = Card::from_name("Shock").unwrap();
    let _scope = fixture_rules::activate(&[(look, &TEMPORARY_LOOK), (cloak, &CLOAK_OWN_TOP)]);
    let mut game = scenario(player);
    let first = put(&mut game, opponent, "Healer's Hawk", Zone::Library);
    game.state.priority = opponent;
    let first_cloak = spawn(&mut game, opponent, cloak, Zone::Hand);
    cast(&mut game, first_cloak, None);
    settle(&mut game);

    let known = |game: &Game, id| {
        game.observe(player)
            .face_down_permanents
            .iter()
            .find(|view| view.object.card == id)
            .unwrap()
            .underlying
    };
    assert_eq!(known(&game, first), None);
    let peek = spawn(&mut game, player, look, Zone::Hand);
    cast(&mut game, peek, None);
    settle(&mut game);
    assert_eq!(known(&game, first), Card::from_name("Healer's Hawk"));

    let smuggler = Card::from_name("Bubble Smuggler").unwrap();
    let disguised = spawn(&mut game, opponent, smuggler, Zone::Hand);
    game.state.active = opponent;
    game.state.priority = opponent;
    let disguised = announce_hand_disguise(&mut game, disguised).card;
    pay(&mut game);
    assert_eq!(game.observe(player).face_down_spells[0].underlying, None);
    settle(&mut game);
    assert_eq!(known(&game, disguised), Some(smuggler));

    game.state.step = Step::End;
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.active, player);
    assert_eq!(known(&game, first), Card::from_name("Healer's Hawk"));
    assert_eq!(known(&game, disguised), Some(smuggler));

    game.state.priority = opponent;
    game.state.players[opponent.index()].mana = [8; 6];
    let second = put(&mut game, opponent, "Grizzly Bears", Zone::Library);
    let second_cloak = spawn(&mut game, opponent, cloak, Zone::Hand);
    cast(&mut game, second_cloak, None);
    settle(&mut game);
    assert_eq!(known(&game, second), None);
}

const CAST_REDUCTION: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ReduceFaceDownSpellCostsThisTurn(1),
            Instruction::ReduceFaceDownSpellCostsThisTurn(1),
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn disguise_from_graveyard() {
    let p = Player::P0;
    for source in ["Serra Paragon", "The Holodeck"] {
        let mut g = scenario(p);
        put(&mut g, p, source, Zone::Battlefield);
        let id = put(&mut g, p, "Bubble Smuggler", Zone::Graveyard);
        g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 3];
        let actions = g.legal_actions();
        let action = actions.iter().find(|a| {
            matches!(a,
        Action::AnnounceSourceGraveyardDisguise { card, .. } if *card == id)
        });
        assert!(action.is_some(), "{source} {actions:?}");
        act(&mut g, action.unwrap().clone());
        pay(&mut g);
        settle(&mut g);
        assert!(g.is_face_down(g.object_ref(id)));
        assert_eq!(stats(&g, id), (2, 2));
        assert_eq!(g.observe(p).source_play_uses.len(), 1);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    }
}

#[test]
fn repeated_graveyard_permissions_reuse_disguise_prices_only_after_a_filter_matches() {
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Noctis, Prince of Lucis", Zone::Battlefield);
    put(&mut g, p, "Encroaching Mycosynth", Zone::Battlefield);
    let card = put(&mut g, p, "Concealed Weapon", Zone::Graveyard);
    let grants = g.graveyard_life_cast_rules(p);
    assert_eq!(grants.len(), 1);
    let rule = grants[0];
    let (artifact, life, counter) = rule;
    for n in [64, 2048] {
        let mut rules = vec![(CastFilter::Instant, life, counter)];
        rules.extend(std::iter::repeat_n(rule, n));
        rules.push((artifact, life, None));
        rules.push((artifact, life + 1, counter));
        let mut offered = Vec::new();
        Game::take_membership_work();
        let stopped = g.check_work(|| {
            g.visit_graveyard_life_casts(p, card, true, &rules, &[], &mut |action| {
                let Action::AnnounceGraveyardWithLife {
                    method: CastMethod::Disguise,
                    life,
                    entry_counter,
                    ..
                } = action
                else {
                    panic!("disguise must precede the printed face")
                };
                offered.push((life, entry_counter));
                offered.len() == 3
            })
        });
        let (_, lookups) = Game::take_membership_work();
        assert_eq!(stopped, Some(true));
        assert_eq!(
            offered,
            [(life, counter), (life, None), (life + 1, counter)]
        );
        assert!(
            (n..=n + 256).contains(&lookups),
            "{n} duplicate grants, {lookups} index reads"
        );
    }
}

#[test]
fn noctis_charges_life_for_a_disguised_artifact_and_gives_it_finality() {
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Noctis, Prince of Lucis", Zone::Battlefield);
    let card = put(&mut g, p, "Concealed Weapon", Zone::Graveyard);
    let action = Action::AnnounceGraveyardWithLife {
        object: g.object_ref(card),
        face: CastFace::Normal,
        method: CastMethod::Disguise,
        flash_surcharge: false,
        life: 3,
        entry_counter: Some(CounterKind::Finality),
    };
    g.state.players[0].mana = [0, 0, 0, 0, 0, 3];
    reject(&mut g, action.clone());
    put(&mut g, p, "Encroaching Mycosynth", Zone::Battlefield);
    g.state.players[0].life = 2;
    reject(&mut g, action.clone());
    g.state.players[0].life = 20;
    act(&mut g, action);
    pay(&mut g);
    let clause = g
        .observe(p)
        .cast_costs
        .unwrap()
        .clauses
        .iter()
        .position(|row| row.clause == CastCostClause::Life(3) && !row.paid)
        .unwrap() as u16;
    act(&mut g, Action::ChooseCastCost { clause });
    settle(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert_eq!(g.state.players[0].life, 17);
    assert!(g.is_face_down(g.object_ref(card)));
    assert_eq!(g.counter_count(card, CounterKind::Finality), 1);
}

#[test]
fn overflow_gives_a_disguised_artifact_finality() {
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Overflow Submatrix", Zone::Battlefield);
    let id = put(&mut g, p, "Branch of Vitu-Ghazi", Zone::Graveyard);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 3];
    let cast = Action::AnnounceSourceGraveyardDisguise {
        card: id,
        source: g.object_ref(source),
        play_kind: SourcePlayKind::GraveyardArtifactCreatureFinality,
    };
    reject(&mut g, cast.clone());
    put(&mut g, p, "Encroaching Mycosynth", Zone::Battlefield);
    act(&mut g, cast);
    pay(&mut g);
    settle(&mut g);
    assert!(g.is_face_down(g.object_ref(id)));
    assert_eq!(g.counter_count(id, CounterKind::Finality), 1);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    let uses = g.observe(p).source_play_uses;
    assert_eq!(uses.len(), 1);
    assert_eq!(uses[0].source, g.object_ref(source));
    assert_eq!(
        uses[0].kind,
        SourcePlayKind::GraveyardArtifactCreatureFinality
    );
    g.move_object(id, Zone::Graveyard);
    assert_eq!(g.object_view(id).zone, Zone::Exile);
}

#[test]
fn inquisitor_offers_a_land_play_and_a_taxed_disguised_spell() {
    let p = Player::P0;
    let mut g = scenario(p.other());
    let name = "Branch of Vitu-Ghazi";
    let inquisitor = put(&mut g, p.other(), "Lightstall Inquisitor", Zone::Hand);
    let id = put(&mut g, p, name, Zone::Hand);
    put(&mut g, p, "Bear Cub", Zone::Hand);
    cast(&mut g, inquisitor, None);
    for _ in 0..4 {
        act(&mut g, Action::Pass);
    }
    let object = g.object_ref(id);
    act(&mut g, Action::SelectResolutionExile { object });
    for _ in 0..80 {
        if g.state.active == p && g.state.step == Step::Main1 {
            break;
        }
        choose(&mut g, |a| {
            matches!(
                a,
                Action::Pass
                    | Action::FinishAttackers
                    | Action::FinishBlockers
                    | Action::PutTrigger { .. }
            )
        });
    }
    assert_eq!(g.actor(), Some(p));
    assert_eq!(g.state.step, Step::Main1);
    assert_eq!(g.object_view(id).zone, Zone::Exile);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 4];
    let object = g.object_ref(id);
    let mut land = g.clone();
    act(&mut land, Action::PlayTaxedExileLand { object });
    assert!(land.object_view(id).tapped);
    let action = Action::AnnounceTaxedExile {
        object,
        face: CastFace::Normal,
        method: CastMethod::Disguise,
        flash_surcharge: false,
        surcharge: std::num::NonZeroU32::new(1).unwrap(),
    };
    resolve_exile_alternative(&mut g, id, name, action);
}

#[test]
fn witness_casts_with_disguise() {
    let p = Player::P0;
    for (name, mana) in [
        ("Girder Goons", [0, 0, 1, 0, 0, 3]),
        ("Basilica Stalker", [0, 0, 0, 0, 0, 3]),
        ("Branch of Vitu-Ghazi", [0, 0, 0, 0, 0, 3]),
    ] {
        let mut g = scenario(p);
        let witness = put(&mut g, p, "Unlucky Witness", Zone::Battlefield);
        let id = put(&mut g, p, name, Zone::Library);
        let spell = put(&mut g, p, "Murder", Zone::Hand);
        cast(&mut g, spell, Some(Target::Card(witness)));
        settle(&mut g);
        assert_eq!(g.object_view(id).zone, Zone::Exile);
        assert_eq!(g.observe(p).paid_exile_allowances[0].remaining, 1);
        g.state.players[p.index()].mana = mana;
        let action = g
            .legal_actions()
            .into_iter()
            .find(|a| match a {
                Action::AnnounceExileAllowanceBlitz { object, .. }
                    if object.card == id && name == "Girder Goons" =>
                {
                    true
                }
                Action::AnnounceExileAllowanceAlternative {
                    object,
                    method: CastMethod::Disguise,
                    ..
                } if object.card == id => true,
                _ => false,
            })
            .unwrap_or_else(|| panic!("missing alternative for {name}"));
        resolve_exile_alternative(&mut g, id, name, action);
        assert!(g.observe(p).paid_exile_allowances.is_empty());
    }
}

#[test]
fn evelyn_casts_with_disguise() {
    let p = Player::P0;
    for (name, mana) in [
        ("Girder Goons", [0, 0, 1, 0, 0, 3]),
        ("Basilica Stalker", [0, 0, 0, 0, 0, 3]),
        ("Branch of Vitu-Ghazi", [0, 0, 0, 0, 0, 3]),
    ] {
        let mut g = scenario(p);
        let evelyn = put(&mut g, p, "Evelyn, the Covetous", Zone::Hand);
        let id = put(&mut g, p.other(), name, Zone::Library);
        cast(&mut g, evelyn, None);
        settle(&mut g);
        assert_eq!(g.object_view(id).zone, Zone::Exile);
        assert_eq!(g.counter_count(id, CounterKind::Collection), 1);
        g.state.players[p.index()].mana = mana;
        let action = g
            .legal_actions()
            .into_iter()
            .find(|a| match a {
                Action::AnnounceLinkedAlternative { object, method, .. } if object.card == id => {
                    *method
                        == if name == "Girder Goons" {
                            CastMethod::Blitz
                        } else {
                            CastMethod::Disguise
                        }
                }
                _ => false,
            })
            .unwrap_or_else(|| panic!("missing alternative for {name}"));
        resolve_exile_alternative(&mut g, id, name, action);
        assert_eq!(g.observe(p).source_play_uses.len(), 1);
    }
}

fn resolve_exile_alternative(g: &mut Game, id: CardId, name: &str, action: Action) {
    let p = Player::P0;
    let mut short = g.clone();
    short.state.players[p.index()].mana[5] -= 1;
    reject(&mut short, action.clone());
    act(g, action);
    pay(g);
    settle(g);
    assert_eq!(g.object_view(id).zone, Zone::Battlefield);
    assert_eq!(g.object_view(id).controller, p);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    if name == "Girder Goons" {
        assert!(g.keywords(id).contains(Keywords::HASTE));
    } else {
        assert!(g.is_face_down(g.object_ref(id)));
        assert_eq!(stats(g, id), (2, 2));
        assert_eq!(
            g.observe(p).face_down_permanents[0].underlying,
            Card::from_name(name)
        );
    }
}

#[test]
fn turn_discount_stacks_for_disguise_from_hand_or_exile_and_expires() {
    let discount = Card::from_name("Opt").unwrap();
    let _scope = fixture_rules::activate(&[(discount, &CAST_REDUCTION)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let smuggler = Card::from_name("Bubble Smuggler").unwrap();
    let hand = spawn(&mut game, player, smuggler, Zone::Hand);
    let exile = spawn(&mut game, player.other(), smuggler, Zone::Exile);
    game.grant_exile_play_permission(player, game.object_ref(exile), false);

    let spell = spawn(&mut game, player, discount, Zone::Hand);
    cast(&mut game, spell, None);
    settle(&mut game);
    let ordinary = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    game.state.players[player.index()].mana = [0, 0, 0, 0, 1, 0];
    reject(&mut game, Action::AnnounceCast { card: ordinary });

    let mut expired = game.clone();
    expired.state.step = Step::End;
    act(&mut expired, Action::Pass);
    act(&mut expired, Action::Pass);
    expired.state.active = player;
    expired.state.priority = player;
    expired.state.step = Step::Main1;
    expired.state.players[player.index()].mana = [0, 0, 0, 0, 1, 0];
    reject(&mut expired, Action::AnnounceDisguise { card: hand });

    for card in [hand, exile] {
        let mut branch = game.clone();
        let action = branch.legal_actions().into_iter().find(|action| {
            matches!(action, Action::AnnounceDisguise { card: id } if *id == card)
                || matches!(action, Action::AnnounceTaxedExile { object, method: CastMethod::Disguise, .. } if object.card == card)
        }).expect("discounted disguise");
        act(&mut branch, action);
        let card = branch
            .state
            .announcing
            .as_ref()
            .unwrap()
            .item
            .source
            .unwrap()
            .id;
        act(
            &mut branch,
            Action::PayCosts {
                payment: [0, 0, 0, 0, 1, 0],
            },
        );
        settle(&mut branch);
        let object = branch.object_ref(card);
        branch.state.players[player.index()].mana = [0, 4, 0, 0, 0, 0];
        reject(&mut branch, turn_up(object, DISGUISE));
    }
}

#[test]
fn casting_a_previously_revealed_disguise_keeps_the_private_hand_choice_concealed() {
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(opponent);
    let first = put(&mut game, player, "Bubble Smuggler", Zone::Hand);
    let second = put(&mut game, player, "Concealed Weapon", Zone::Hand);
    let unchanged = put(&mut game, player, "Forest", Zone::Hand);
    let discarded = put(&mut game, player, "Shock", Zone::Hand);
    let spell = put(&mut game, opponent, "Cerebral Confiscation", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, Action::ChooseMode { mode: 1 });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(player),
        },
    );
    pay(&mut game);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let object = game.object_ref(discarded);
    act(&mut game, Action::ChooseRevealedDiscard { object });
    for card in [first, second, unchanged] {
        assert!(
            game.observe(opponent)
                .known_hand
                .contains(&game.object_ref(card))
        );
    }

    game.state.active = player;
    game.state.priority = player;
    let saved = game.snapshot();
    let mut other = game.clone();
    let mut indexed = game.clone();
    let announce = Action::AnnounceDisguise { card: first };
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == announce)
        .unwrap();
    let first_spell = announce_hand_disguise(&mut game, first);
    let second_spell = announce_hand_disguise(&mut other, second);
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    assert_eq!(indexed.snapshot(), game.snapshot());
    assert_eq!(first_spell, second_spell);
    let public = |game: &Game| {
        let mut view = game.observe(opponent);
        view.revision = 0;
        assert_eq!(view.known_hand, [game.object_ref(unchanged)]);
        assert!(
            view.face_down_spells
                .iter()
                .all(|row| row.underlying.is_none())
        );
        assert!(
            view.face_down_permanents
                .iter()
                .all(|row| row.underlying.is_none())
        );
        serde_json::to_value(view).unwrap()
    };
    assert_eq!(public(&game), public(&other));
    reject(&mut game, Action::PayCosts { payment: [0; 6] });
    for branch in [&mut game, &mut other] {
        pay(branch);
    }
    assert_eq!(public(&game), public(&other));
    settle(&mut game);
    settle(&mut other);
    assert_eq!(public(&game), public(&other));
    assert_eq!(
        game.observe(player).face_down_permanents[0].underlying,
        Card::from_name("Bubble Smuggler")
    );
    assert_eq!(
        other.observe(player).face_down_permanents[0].underlying,
        Card::from_name("Concealed Weapon")
    );
    indexed.restore(&saved).unwrap();
    assert!(
        indexed
            .observe(opponent)
            .known_hand
            .contains(&indexed.object_ref(first))
    );
}
