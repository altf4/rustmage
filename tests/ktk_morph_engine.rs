//! Nonmana morph costs, private looks and exact face-down arrivals.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::authored::{CardExtras, CardRules},
    cards::*,
    engine::*,
};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const COST: ManaCost = ManaCost::with_symbols(1, &[ChoiceColor::Blue]);
const MANA_MORPH: CardRules = CardRules {
    effect: Effect::Creature(4, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfDies,
        &[Instruction::ReturnDepartedPermanentFaceDownUnderYourControl],
    )],
    extras: &CardExtras {
        morph: Some(MorphSpec {
            mana: COST,
            megamorph: false,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn reveal_rules(color: ChoiceColor) -> &'static CardRules {
    macro_rules! reveal {
        ($color:expr) => {{
            const RULES: CardRules = CardRules {
                effect: Effect::Creature(3, 1),
                triggers: &[TriggeredAbility::untargeted(
                    TriggerCondition::SelfTurnedFaceUp,
                    &[Instruction::gain_life(2)],
                )],
                extras: &CardExtras {
                    reveal_morph: Some($color),
                    ..CardExtras::EMPTY
                },
                ..CardRules::EMPTY
            };
            &RULES
        }};
    }
    match color {
        ChoiceColor::White => reveal!(ChoiceColor::White),
        ChoiceColor::Blue => reveal!(ChoiceColor::Blue),
        ChoiceColor::Black => reveal!(ChoiceColor::Black),
        ChoiceColor::Red => reveal!(ChoiceColor::Red),
        ChoiceColor::Green => reveal!(ChoiceColor::Green),
    }
}

fn cast_morph(game: &mut Game, player: Player) -> ObjectRef {
    let card = spawn(game, player, Card::GrizzlyBears, Zone::Hand);
    act(game, Action::AnnounceMorph { card });
    pay(game);
    let hidden = game.observe(player.other()).face_down_spells[0];
    assert_eq!(hidden.cause, FaceDownCause::Morph);
    assert_eq!(hidden.underlying, None);
    settle(game);
    let object = game.object_ref(hidden.object.card);
    assert_eq!(stats(game, object.card), (2, 2));
    object
}

fn manifest(game: &mut Game, player: Player, name: &str) -> ObjectRef {
    let id = put(game, player, name, Zone::Library);
    let entry = game
        .face_down_entry(game.object_ref(id), player, FaceDownCause::Manifest, false)
        .unwrap();
    game.stage_entries(vec![entry], None);
    assert!(!game.advance_entries());
    game.observe(player)
        .face_down_permanents
        .last()
        .unwrap()
        .object
}

fn hand(game: &mut Game, player: Player, name: &str) -> ObjectRef {
    let id = put(game, player, name, Zone::Hand);
    game.object_ref(id)
}

#[test]
fn reveal_morph_checks_each_color_and_both_incarnations_before_disclosure() {
    let names = ["Savannah Lions", "Opt", "Duress", "Shock", "Llanowar Elves"];
    for color in ChoiceColor::ALL {
        let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, reveal_rules(color))]);
        let mut game = scenario(P);
        game.state.players[P.index()].mana = [0, 0, 0, 0, 0, 3];
        let object = cast_morph(&mut game, P);
        let action = |reveal| Action::TurnFaceUpRevealing { object, reveal };
        let foreign = hand(&mut game, Q, names[color.index()]);
        let wrong = hand(&mut game, P, names[(color.index() + 1) % 5]);
        let land = hand(&mut game, P, "Forest");
        for reveal in [wrong, foreign, land] {
            reject(&mut game, action(reveal));
        }
        assert!(
            !game
                .legal_actions()
                .iter()
                .any(|a| matches!(a, Action::TurnFaceUpRevealing { .. }))
        );
        let stale = hand(&mut game, P, names[color.index()]);
        game.move_object(stale.card, Zone::Graveyard);
        game.move_object(stale.card, Zone::Hand);
        reject(&mut game, action(stale));
        let reveal = game.object_ref(stale.card);
        reject(
            &mut game,
            Action::TurnFaceUpRevealing {
                object: ObjectRef {
                    generation: object.generation + 1,
                    ..object
                },
                reveal,
            },
        );
        let before = game.observe(Q);
        assert_eq!(before.face_down_permanents[0].underlying, None);
        assert!(!before.actions.contains(&action(reveal)));
        let other = hand(&mut game, P, names[color.index()]);
        let chosen = action(other);
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == chosen)
            .unwrap();
        assert_eq!(
            serde_json::from_value::<Action>(serde_json::to_value(&chosen).unwrap()).unwrap(),
            chosen
        );
        let saved = game.snapshot();
        let mut branch = game.clone();
        act(&mut game, chosen);
        branch.apply_index(P, branch.revision(), index).unwrap();
        assert_eq!(branch.snapshot(), game.snapshot());
        let public = game.observe(Q);
        assert!(public.known_hand.contains(&other));
        assert!(
            public
                .objects
                .iter()
                .any(|o| o.reference == other && o.zone == Zone::Hand)
        );
        assert!(
            public
                .zone_reveals
                .iter()
                .any(|row| row.from == Zone::Hand && row.card == game.object_view(other.card).card)
        );
        assert_eq!(game.object_ref(object.card), object);
        assert_eq!(stats(&game, object.card), (3, 1));
        assert_eq!(game.state.players[P.index()].mana, [0; 6]);
        assert_eq!(game.state.stack.len(), 1);
        assert_eq!(game.state.players[P.index()].life, STARTING_LIFE);
        settle(&mut game);
        assert_eq!(game.state.players[P.index()].life, STARTING_LIFE + 2);
        branch.restore(&saved).unwrap();
        assert_eq!(branch.observe(Q).face_down_permanents[0].underlying, None);
        assert!(!branch.observe(Q).known_hand.contains(&other));
        act(&mut branch, action(reveal));
        assert!(!branch.observe(Q).known_hand.contains(&other));
    }
}

#[test]
fn reveal_menu_indexes_a_multicolor_hand_once_and_raw_checks_only_the_named_card() {
    let other = Card::from_name("Horned Turtle").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, reveal_rules(ChoiceColor::Blue)),
        (other, reveal_rules(ChoiceColor::White)),
    ]);
    let mut game = scenario(Q);
    game.state.players[Q.index()].mana = [0; 6];
    let mut objects = Vec::new();
    for _ in 0..12 {
        for name in ["Grizzly Bears", "Horned Turtle"] {
            objects.push(manifest(&mut game, Q, name));
        }
        hand(&mut game, Q, "Shock");
    }
    let reveal = hand(&mut game, Q, "Absorb");
    let expected: Vec<_> = objects
        .iter()
        .map(|&object| Action::TurnFaceUpRevealing { object, reveal })
        .collect();
    Game::take_morph_reveal_rows();
    let menu: Vec<_> = game
        .legal_actions()
        .into_iter()
        .filter(|a| matches!(a, Action::TurnFaceUpRevealing { .. }))
        .collect();
    assert_eq!(menu, expected);
    assert_eq!(Game::take_morph_reveal_rows(), game.state.objects.len());
    let chosen = expected.last().unwrap().clone();
    act(&mut game, chosen);
    assert_eq!(Game::take_morph_reveal_rows(), 1);
    assert!(game.observe(P).known_hand.contains(&reveal));
    settle(&mut game);
    act(&mut game, expected[0].clone());
    assert_eq!(game.observe(P).known_hand, [reveal]);
}

#[test]
fn manifested_creature_keeps_its_printed_route_and_ability_removal_stops_reveal_morph() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, reveal_rules(ChoiceColor::Green))]);
    let mut game = scenario(P);
    let object = manifest(&mut game, P, "Grizzly Bears");
    let reveal = hand(&mut game, P, "Llanowar Elves");
    let special = Action::TurnFaceUpRevealing { object, reveal };
    let printed = Action::BeginFaceUp {
        object,
        cost: ManaCost::with_symbols(1, &[ChoiceColor::Green]),
    };
    assert!(game.legal_actions().contains(&special));
    assert!(game.legal_actions().contains(&printed));
    let aura = put(&mut game, P, "Imprisoned in the Moon", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(object.card)));
    settle(&mut game);
    assert!(game.is_face_down(object));
    reject(&mut game, special);
    assert!(!game.observe(Q).known_hand.contains(&reveal));
    act(&mut game, printed);
    choose(&mut game, |a| matches!(a, Action::PayFaceUp { .. }));
    assert!(!game.is_face_down(object));
    assert!(game.state.stack.is_empty());
}

#[test]
fn ordinary_morph_uses_mana_without_megamorph_and_death_returns_to_the_controller() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &MANA_MORPH)]);
    let mut game = scenario(P);
    let object = cast_morph(&mut game, P);
    let begin = Action::BeginMorphFaceUp { object, cost: COST };
    game.state.players[P.index()].mana = [0, 0, 0, 0, 0, 2];
    reject(&mut game, begin.clone());
    game.state.players[P.index()].mana = [0, 1, 0, 0, 0, 1];
    act(&mut game, begin);
    act(
        &mut game,
        Action::PayFaceUp {
            payment: [0, 1, 0, 0, 0, 1],
        },
    );
    assert_eq!(stats(&game, object.card), (4, 1));
    assert_eq!(game.counter_count(object.card, CounterKind::PlusOne), 0);
    game.change_controller(object, Q);
    game.state.players[P.index()].mana = [8; 6];
    let spell = put(&mut game, P, "Day of Judgment", Zone::Hand);
    cast(&mut game, spell, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.object_view(object.card).zone, Zone::Graveyard);
    assert_eq!(game.state.stack.last().unwrap().controller, Q);
    let saved = game.snapshot();
    let mut stale = game.clone();
    stale.move_object(object.card, Zone::Exile);
    stale.move_object(object.card, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(object.card).zone, Zone::Graveyard);
    settle(&mut game);
    let returned = game.observe(P).face_down_permanents[0];
    assert_eq!(returned.underlying, Some(Card::GrizzlyBears));
    assert_eq!(returned.cause, FaceDownCause::OtherEffect);
    assert_ne!(returned.object, object);
    assert_eq!(game.object_view(returned.object.card).owner, P);
    assert_eq!(game.object_view(returned.object.card).controller, Q);
    assert_eq!(stats(&game, returned.object.card), (2, 2));
    stale.restore(&saved).unwrap();
    settle(&mut stale);
    assert_eq!(game.snapshot(), stale.snapshot());
    act(&mut game, Action::Pass);
    act(
        &mut game,
        Action::BeginMorphFaceUp {
            object: returned.object,
            cost: COST,
        },
    );
}

const LOOK: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(COST),
        TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::FaceDown,
        })),
        &[Instruction::LookAtFaceDownTarget],
    )],
    ..CardRules::EMPTY
};

#[test]
fn private_look_learns_only_the_surviving_target_without_revealing_or_turning_it() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &LOOK)]);
    let mut game = scenario(P);
    let source = spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield);
    let target = manifest(&mut game, Q, "Shock");
    let other = manifest(&mut game, Q, "Bear Cub");
    let own = manifest(&mut game, P, "Forest");
    act(
        &mut game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    let select = |object: ObjectRef| Action::ChooseTarget {
        target: Target::Card(object.card),
    };
    let invalid = select(game.object_ref(source));
    reject(&mut game, invalid);
    assert!(game.legal_actions().contains(&select(own)));
    act(&mut game, select(target));
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);
    let face = |game: &Game, object| {
        game.observe(P)
            .face_down_permanents
            .into_iter()
            .find(|row| row.object == object)
            .unwrap()
            .underlying
    };
    assert_eq!(face(&game, target), None);
    let saved = game.snapshot();
    let mut stale = game.clone();
    stale.move_object(target.card, Zone::Exile);
    let movement = stale
        .face_down_entry(
            stale.object_ref(target.card),
            Q,
            FaceDownCause::Manifest,
            false,
        )
        .unwrap();
    stale.stage_entries(vec![movement], None);
    assert!(!stale.advance_entries());
    settle(&mut stale);
    let returned = stale
        .observe(Q)
        .face_down_permanents
        .into_iter()
        .find(|row| row.underlying == Card::from_name("Shock"))
        .unwrap()
        .object;
    assert_ne!(returned, target);
    assert_eq!(face(&stale, returned), None);
    settle(&mut game);
    assert_eq!(face(&game, target), Card::from_name("Shock"));
    assert_eq!(face(&game, other), None);
    assert!(game.observe(Q).zone_reveals.is_empty());
    assert!(game.is_face_down(target));
    stale.restore(&saved).unwrap();
    assert_eq!(face(&stale, target), None);
    settle(&mut stale);
    assert_eq!(stale.snapshot(), game.snapshot());
}

const WATCH: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::enters_you(EntryPredicate::FaceDownCreature),
            &[Instruction::gain_life(1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::ControlledPermanentTurnedFaceUpIfCreature,
            &[Instruction::grow(Subject::Event, 2, 2)],
        ),
    ],
    ..CardRules::EMPTY
};

#[test]
fn entry_and_turn_up_watchers_use_the_current_creature_and_exact_incarnation() {
    let watcher = Card::from_name("Doubling Season").unwrap();
    let _rules = fixture_rules::activate(&[(watcher, &WATCH)]);
    let mut game = scenario(P);
    let source = spawn(&mut game, P, watcher, Zone::Battlefield);
    manifest(&mut game, Q, "Bear Cub");
    let body = manifest(&mut game, P, "Grizzly Bears");
    let land = manifest(&mut game, P, "Forest");
    game.give_priority();
    game.prepare_triggers();
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |a| matches!(a, Action::PutTrigger { .. }));
    }
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, STARTING_LIFE + 2);
    assert!(game.turn_manifest_face_up(land, P));
    assert!(game.state.pending_triggers.is_empty());
    assert!(game.turn_manifest_face_up(body, P));
    game.give_priority();
    game.prepare_triggers();
    let mut stale = game.clone();
    stale.move_object(body.card, Zone::Exile);
    stale.move_object(body.card, Zone::Battlefield);
    settle(&mut stale);
    assert_eq!(stats(&stale, body.card), (2, 2));
    settle(&mut game);
    assert_eq!(stats(&game, body.card), (4, 4));

    let concealed = manifest(&mut game, Q, "Horned Turtle");
    let moon = put(&mut game, P, "Imprisoned in the Moon", Zone::Hand);
    cast(&mut game, moon, Some(Target::Card(concealed.card)));
    settle(&mut game);
    let source = game.object_view(source);
    let entered = game.object_view(concealed.card);
    assert!(game.entry_predicate_matches(EntryPredicate::FaceDown, &source, &entered));
    assert!(!game.entry_predicate_matches(EntryPredicate::FaceDownCreature, &source, &entered));
}

fn mixed_morphs(width: usize) -> (Game, Vec<ObjectRef>) {
    let mut game = scenario(Q);
    game.state.players[P.index()].mana = [0; 6];
    let ids: Vec<_> = (0..width)
        .map(|i| {
            let card = if i % 2 == 0 {
                Card::HillGiant
            } else {
                Card::GrizzlyBears
            };
            spawn(&mut game, P, card, Zone::Library)
        })
        .collect();
    let entries = ids
        .iter()
        .map(|&id| {
            game.face_down_entry(game.object_ref(id), P, FaceDownCause::Morph, false)
                .unwrap()
        })
        .collect();
    game.stage_entries(entries, None);
    assert!(!game.advance_entries());
    let objects: Vec<_> = ids.into_iter().map(|id| game.object_ref(id)).collect();
    game.state.priority = P;
    (game, objects)
}

#[test]
fn mixed_reveal_morphs_share_removal_and_attachment_checks_within_the_visit() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, reveal_rules(ChoiceColor::Red)),
        (Card::GrizzlyBears, reveal_rules(ChoiceColor::White)),
    ]);
    for width in [40, 171] {
        let (mut game, objects) = mixed_morphs(width);
        let bear = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
        let unrelated = game.object_ref(bear);
        for (i, &object) in objects.iter().enumerate() {
            let aura = put(&mut game, Q, "Ray of Frost", Zone::Battlefield);
            // Both concealed objects start out colorless. Only the first
            // would be red after turning face up and lose its morph ability.
            let target = if i < 2 { object } else { unrelated };
            game.state.objects[aura as usize].attached_to = Some(target);
        }
        let reveal = hand(&mut game, P, "Lightning Helix");
        let action = |object| Action::TurnFaceUpRevealing { object, reveal };
        let budget = 512 * game.state.objects.len();
        Game::limit_next_legality_check(budget);
        let menu = game.legal_action_space();
        assert!(
            !menu.manual_actions,
            "incomplete morph menu at width {width}"
        );
        let offered = menu
            .choices
            .iter()
            .filter(|a| matches!(a, Action::TurnFaceUpRevealing { .. }))
            .cloned()
            .collect::<Vec<_>>();
        assert_eq!(
            offered,
            objects[1..].iter().copied().map(action).collect::<Vec<_>>()
        );
        reject(&mut game, action(objects[0]));
        let chosen = action(*objects.last().unwrap());
        let index = menu.choices.iter().position(|a| *a == chosen).unwrap();
        let mut indexed = game.clone();
        Game::limit_next_legality_check(budget);
        indexed.apply_index(P, indexed.revision(), index).unwrap();
        Game::limit_next_legality_check(budget);
        act(&mut game, chosen);
        assert_eq!(game.snapshot(), indexed.snapshot());
    }
}

#[test]
fn reveal_morph_shares_masked_recipes_and_uses_the_top_temporary_copy() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, reveal_rules(ChoiceColor::Red)),
        (Card::GrizzlyBears, reveal_rules(ChoiceColor::Green)),
    ]);
    for width in [40, 171] {
        let mut game = scenario(P);
        let start = game.state.objects.len();
        game.stage_copy_creation(P, CopyRecipe::new(Card::GrizzlyBears), width as u128);
        game.advance_replacements(true);
        game.advance_entries();
        let objects: Vec<_> = (start..start + width)
            .map(|i| game.object_ref(i as CardId))
            .collect();
        for (i, &object) in objects.iter().enumerate() {
            if i % 2 == 0 {
                game.apply_temporary_copy(
                    object,
                    CopyRecipe::new(Card::HillGiant),
                    CopyDeadline::EndOfTurn,
                );
            }
            game.turn_permanent_face_down(object);
        }
        let green = hand(&mut game, P, "Llanowar Elves");
        let red = hand(&mut game, P, "Shock");
        let mut actions = Vec::new();
        let mut reveals = None;
        Game::take_relation_reads();
        Game::limit_next_legality_check(64 * game.state.objects.len());
        game.check_work(|| {
            ability_evaluation::during_visit(&game, || {
                for &object in &objects {
                    game.visit_face_up_actions(P, object, None, &mut reveals, &mut |action| {
                        actions.push(action);
                        false
                    });
                }
            })
        })
        .expect("bounded face-down and copy lookup work");
        let reads = Game::take_relation_reads();
        assert!(
            reads <= 3 * width,
            "{reads} relation reads for {width} copies"
        );
        assert_eq!(actions.len(), width);
        for (i, &object) in objects.iter().enumerate() {
            let reveal = if i % 2 == 0 { red } else { green };
            assert_eq!(actions[i], Action::TurnFaceUpRevealing { object, reveal });
        }
        reject(
            &mut game,
            Action::TurnFaceUpRevealing {
                object: objects[0],
                reveal: green,
            },
        );
        act(&mut game, actions[0].clone());
        assert_eq!(game.object_view(objects[0].card).card, Card::HillGiant);
    }
}

fn check_morph_board(mut game: Game, eligible: &[ObjectRef], label: &str) {
    let reveal = hand(&mut game, P, "Lightning Helix");
    let action = |object| Action::TurnFaceUpRevealing { object, reveal };
    let size = game.state.objects.len();
    let budget = 512 * size;
    let before = ability_evaluation::EVALUATION_COUNT.get();
    Game::limit_next_legality_check(budget);
    let menu = game.legal_action_space();
    let evaluations = ability_evaluation::EVALUATION_COUNT.get() - before;
    assert!(
        !menu.manual_actions,
        "partial {label} menu for {size} objects"
    );
    assert!(
        evaluations <= 4,
        "{evaluations} evaluations for {size} objects with {label}"
    );
    assert_eq!(
        menu.choices
            .iter()
            .filter(|a| matches!(a, Action::TurnFaceUpRevealing { .. }))
            .cloned()
            .collect::<Vec<_>>(),
        eligible.iter().copied().map(action).collect::<Vec<_>>(),
        "{label} menu for {size} objects"
    );
    let chosen = action(*eligible.last().unwrap());
    let index = menu.choices.iter().position(|a| *a == chosen).unwrap();
    let mut indexed = game.clone();
    Game::limit_next_legality_check(budget);
    indexed.apply_index(P, indexed.revision(), index).unwrap();
    Game::limit_next_legality_check(budget);
    act(&mut game, chosen);
    assert_eq!(game.snapshot(), indexed.snapshot());
}

#[test]
fn reveal_morph_checks_each_attached_ray_once_using_the_prospective_color() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, reveal_rules(ChoiceColor::Red)),
        (Card::GrizzlyBears, reveal_rules(ChoiceColor::White)),
    ]);
    for width in [40, 171] {
        let (mut game, objects) = mixed_morphs(width);
        for &object in &objects {
            let aura = put(&mut game, Q, "Ray of Frost", Zone::Battlefield);
            game.state.objects[aura as usize].attached_to = Some(object);
        }
        let eligible = objects
            .iter()
            .copied()
            .skip(1)
            .step_by(2)
            .collect::<Vec<_>>();
        check_morph_board(game, &eligible, "Ray of Frost");
    }
}

#[test]
fn reveal_morph_excludes_unrelated_land_token_and_counter_effects_once() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, reveal_rules(ChoiceColor::Red)),
        (Card::GrizzlyBears, reveal_rules(ChoiceColor::White)),
    ]);
    for provider in ["Blood Sun", "Poppet Factory", "Sludge Monster"] {
        for width in [40, 171] {
            let (mut game, objects) = mixed_morphs(width);
            put(&mut game, P, provider, Zone::Battlefield);
            check_morph_board(game, &objects, provider);
        }
    }
}

#[test]
fn prospective_morph_keeps_color_setters_and_checks_if_the_ray_is_active() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, reveal_rules(ChoiceColor::Red)),
        (Card::GrizzlyBears, reveal_rules(ChoiceColor::White)),
    ]);
    let (mut game, objects) = mixed_morphs(5);
    let auras = objects
        .iter()
        .map(|&object| {
            let aura = put(&mut game, Q, "Ray of Frost", Zone::Battlefield);
            game.state.objects[aura as usize].attached_to = Some(object);
            game.object_ref(aura)
        })
        .collect::<Vec<_>>();
    let reveal = hand(&mut game, P, "Lightning Helix");
    let action = |object| Action::TurnFaceUpRevealing { object, reveal };
    game.set_color_effects(
        &[objects[0].card],
        colors::BLUE,
        AnimationDuration::EndOfTurn,
    );
    game.set_color_effects(
        &[objects[1].card],
        colors::RED,
        AnimationDuration::EndOfTurn,
    );
    // One removal disables the Aura before its effect starts. The other
    // unconditionally removes morph from a nonred creature.
    game.remove_abilities_exact(
        &[auras[2], objects[3]],
        objects[0],
        P,
        AnimationDuration::EndOfTurn,
    );
    let offered = game.legal_actions();
    for (i, &object) in objects.iter().enumerate() {
        let available = matches!(i, 0 | 2);
        let mut projected = game.clone();
        projected.materialize_face_up(object);
        assert_eq!(
            projected.printed_abilities_available(object.card),
            available
        );
        assert_eq!(offered.contains(&action(object)), available);
        if !available {
            reject(&mut game, action(object));
        }
    }
    act(&mut game, action(objects[0]));
    assert_eq!(game.object_view(objects[0].card).colors, colors::BLUE);
}

#[test]
fn morph_still_checks_creatures_that_are_lands_tokens_or_have_slime_counters() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, reveal_rules(ChoiceColor::Red)),
        (Card::GrizzlyBears, reveal_rules(ChoiceColor::White)),
    ]);
    let (mut game, objects) = mixed_morphs(2);
    let reveal = hand(&mut game, P, "Lightning Helix");
    let action = |object| Action::TurnFaceUpRevealing { object, reveal };
    let mut lands = game.clone();
    put(&mut lands, P, "Ashaya, Soul of the Wild", Zone::Battlefield);
    put(&mut lands, Q, "Blood Sun", Zone::Battlefield);
    reject(&mut lands, action(objects[0]));

    let mut slime = game.clone();
    put(&mut slime, Q, "Sludge Monster", Zone::Battlefield);
    slime.add_counter(objects[0].card, CounterKind::Slime, 1);
    reject(&mut slime, action(objects[0]));
    assert!(slime.legal_actions().contains(&action(objects[1])));

    let id = game.state.objects.len() as CardId;
    game.stage_copy_creation(P, CopyRecipe::new(Card::GrizzlyBears), 1);
    game.advance_replacements(true);
    game.advance_entries();
    let token = game.object_ref(id);
    game.turn_permanent_face_down(token);
    assert!(game.legal_actions().contains(&action(token)));
    put(&mut game, P, "Poppet Factory", Zone::Battlefield);
    reject(&mut game, action(token));
    assert!(game.legal_actions().contains(&action(objects[1])));
}

#[test]
fn masked_token_views_and_recipes_survive_copy_expiry_before_or_after_turn_up() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, reveal_rules(ChoiceColor::Red)),
        (Card::GrizzlyBears, reveal_rules(ChoiceColor::Green)),
    ]);
    let mut game = scenario(P);
    let start = game.state.objects.len() as CardId;
    let mut base = CopyRecipe::new(Card::GrizzlyBears);
    base.overrides = Some(CopyOverrides {
        name: Some("Forest Guardian"),
        ..CopyOverrides::NONE
    });
    game.stage_copy_creation(P, base, 2);
    game.advance_replacements(true);
    game.advance_entries();
    let first = game.object_ref(start);
    let second = game.object_ref(start + 1);
    let temporary = CopyRecipe::new(Card::HillGiant);
    game.apply_temporary_copy(first, temporary, CopyDeadline::EndOfTurn);
    game.turn_permanent_face_down(first);
    game.turn_permanent_face_down(second);
    game.apply_temporary_copy(second, temporary, CopyDeadline::EndOfTurn);
    let green = hand(&mut game, P, "Llanowar Elves");
    let red = hand(&mut game, P, "Shock");
    let action = |object, reveal| Action::TurnFaceUpRevealing { object, reveal };
    let masked = |game: &Game, object| {
        let public = game.try_observe(Q).unwrap();
        let view = public
            .objects
            .iter()
            .find(|o| o.reference == object)
            .unwrap();
        assert!(view.is_token() && view.copy_recipe.is_none());
        let token = view.token.as_ref().unwrap();
        assert_eq!((token.name, token.subtypes, token.colors), ("", "", 0));
        assert_eq!((view.power, view.toughness), (2, 2));
        assert_eq!(game.copy_ability_origin(object), None);
        assert!(!public.actions.contains(&action(object, red)));
    };
    masked(&game, first);
    masked(&game, second);
    let saved = game.snapshot();
    let chosen = action(second, red);
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == chosen)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(P, indexed.revision(), index).unwrap();
    act(&mut game, chosen);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.object_view(second.card).card, Card::HillGiant);
    assert!(game.try_observe(Q).unwrap().known_hand.contains(&red));
    settle(&mut game);
    assert!(game.expire_temporary_copies(true));
    assert_eq!(game.copy_recipe(second), Some(base));
    assert_eq!(game.object_view(second.card).name, "Forest Guardian");
    masked(&game, first);
    reject(&mut game, action(first, red));
    act(&mut game, action(first, green));
    assert_eq!(game.copy_recipe(first), Some(base));

    game.restore(&saved).unwrap();
    masked(&game, second);
    assert!(!game.try_observe(Q).unwrap().known_hand.contains(&red));
    assert!(game.expire_temporary_copies(true));
    let departed = game.move_object(first.card, Zone::Graveyard);
    assert_eq!(departed.before.token.unwrap().name, "");
    assert_eq!(game.copy_recipe(departed.after), Some(base));
    masked(&game, second);
}
