//! Brigid's paid face changes, exact transformation history, and transforming token copies.
use crate::ecl_scenarios::{cast, checked, named, settle, setup};
use rustmage_core::cards::*;
use rustmage_core::engine::ability_world::CharacteristicWorld;
use rustmage_core::engine::*;

const INCUBATOR: Card = Card::from_catalogue_id(6068);
const CREATE_INCUBATORS: authored::CardRules = authored::CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CreateTokensEnteringWithCounters {
                token: INCUBATOR,
                amount: 1,
                kind: CounterKind::PlusOne,
                counters: AmountValue::Fixed(3),
            },
            Instruction::CreateTokensEnteringWithCounters {
                token: INCUBATOR,
                amount: 1,
                kind: CounterKind::PlusOne,
                counters: AmountValue::Fixed(0),
            },
        ],
    ),
    ..authored::CardRules::EMPTY
};
const COPY_INCUBATOR_TEST: authored::CardRules = authored::CardRules {
    effect: Effect::Spell(
        authored::one(authored::object(16)),
        &[Instruction::copy_tokens(Subject::Targets, 1)],
    ),
    ..authored::CardRules::EMPTY
};
const OBSERVE_INCUBATOR_CREATURE_ENTRY: authored::CardRules = authored::CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_OTHER_CREATURE_ENTERS,
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(1)],
    }],
    ..authored::CardRules::EMPTY
};

#[test]
fn ecl_incubator_factory_creates_and_copies_both_transforming_faces() {
    let player = Player::P0;
    let _fixture = fixture_rules::activate(&[
        (Card::Divination, &CREATE_INCUBATORS),
        (Card::from_name("Opt").unwrap(), &COPY_INCUBATOR_TEST),
        (
            Card::from_name("Bear Cub").unwrap(),
            &OBSERVE_INCUBATOR_CREATURE_ENTRY,
        ),
    ]);
    let back = Card::from_name("@token/incubator-phyrexian").unwrap();
    assert_eq!(Card::from_name("@token/incubator"), Some(INCUBATOR));
    assert_eq!(INCUBATOR.back_face(), Some(back));
    assert_eq!(back.face_parent(), Some(INCUBATOR));
    for (face, name, subtype) in [
        (INCUBATOR, "Incubator Token", "Incubator"),
        (back, "Phyrexian Token", "Phyrexian"),
    ] {
        let metadata = face.token_info().unwrap();
        assert_eq!(metadata.name, name);
        assert_eq!(metadata.subtypes, subtype);
        assert_eq!(metadata.colors, 0);
    }

    let mut game = setup(player);
    named(&mut game, player, "Bear Cub", Zone::Battlefield);
    let create = named(&mut game, player, "Divination", Zone::Hand);
    cast(&mut game, create, None, &[]);
    settle(&mut game);
    let originals: Vec<_> = game
        .state
        .objects
        .iter()
        .enumerate()
        .filter(|(_, object)| object.zone == Zone::Battlefield && object.card == INCUBATOR)
        .map(|(id, _)| game.object_ref(id as CardId))
        .collect();
    let [original, empty] = originals.as_slice() else {
        panic!("expected exactly two created Incubators");
    };
    assert_eq!(game.counter_count(original.card, CounterKind::PlusOne), 3);
    assert_eq!(game.counter_count(empty.card, CounterKind::PlusOne), 0);
    let front = game.object_view(original.card);
    assert!(front.is_token() && front.has_subtype("Incubator"));
    assert_eq!(front.kinds, 16);
    assert_eq!(front.colors, 0);

    let copy_front = named(&mut game, player, "Opt", Zone::Hand);
    cast(&mut game, copy_front, None, &[Target::Card(original.card)]);
    settle(&mut game);
    let front_copy = game
        .state
        .objects
        .iter()
        .enumerate()
        .find_map(|(id, object)| {
            let reference = game.object_ref(id as CardId);
            (object.zone == Zone::Battlefield
                && object.card == INCUBATOR
                && !originals.contains(&reference))
            .then_some(reference)
        })
        .unwrap();
    assert_eq!(game.counter_count(front_copy.card, CounterKind::PlusOne), 0);

    for object in [*original, front_copy] {
        checked(
            &mut game,
            Action::Activate {
                card: object.card,
                ability: 0,
                target: None,
                payment: [0, 0, 0, 0, 0, 2],
                counter_payment: Counters::default(),
            },
        );
        settle(&mut game);
    }
    assert_ne!(
        game.state.objects[front_copy.card as usize].zone,
        Zone::Battlefield
    );
    let transformed = game.object_view(original.card);
    assert_eq!(transformed.reference, *original);
    assert_eq!(transformed.card, back);
    assert!(transformed.is_token() && transformed.has_subtype("Phyrexian"));
    assert_eq!(transformed.kinds, 17);
    assert_eq!(transformed.colors, 0);
    assert_eq!((transformed.power, transformed.toughness), (3, 3));
    assert!(!game.legal_actions().iter().any(|action| matches!(
        action,
        Action::Activate { card, .. } | Action::AnnounceActivate { card, .. }
            if *card == original.card
    )));

    let copy_back = named(&mut game, player, "Opt", Zone::Hand);
    assert_eq!(game.state.players[player.index()].life, 20);
    cast(&mut game, copy_back, None, &[Target::Card(original.card)]);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 21);
    let living_faces: Vec<_> = game
        .state
        .objects
        .iter()
        .filter(|object| {
            object.zone == Zone::Battlefield && [INCUBATOR, back].contains(&object.card)
        })
        .map(|object| object.card)
        .collect();
    assert_eq!(living_faces, [back, INCUBATOR]);
}

const ALL_COLOR_PROTECTION: Keywords = Keywords::PROTECTION_WHITE
    .union(Keywords::PROTECTION_BLUE)
    .union(Keywords::PROTECTION_BLACK)
    .union(Keywords::PROTECTION_RED)
    .union(Keywords::PROTECTION_GREEN);
const FRONT: &str = "Brigid, Clachan's Heart";
const BACK: &str = "Brigid, Doun's Mind";
fn payment(g: &mut Game) {
    g.prepare_triggers();
    for _ in 0..40 {
        if matches!(g.state.pending, Pending::ResolutionMana { .. }) {
            return;
        }
        let action = if g.state.pending == Pending::Priority {
            Action::Pass
        } else {
            g.legal_actions()
                .into_iter()
                .find(|a| matches!(a, Action::PutTrigger { .. }))
                .unwrap()
        };
        checked(g, action);
    }
    panic!("no transform payment");
}
fn transform_paid(g: &mut Game, color: usize) {
    g.begin_step(Step::Main1);
    payment(g);
    let mut mana = [0; 6];
    mana[color] = 1;
    checked(g, Action::PayResolutionMana { payment: mana });
    settle(g);
}
fn kithkin_count(g: &Game) -> usize {
    g.state
        .objects
        .iter()
        .filter(|o| {
            o.card == Card::from_name("@token/c48e9e904360e4cee1deeed8").unwrap()
                && o.zone == Zone::Battlefield
        })
        .count()
}
#[test]
fn ecl_transform_brigid_paid_front_and_both_first_main_choices() {
    for p in [Player::P0, Player::P1] {
        let mut g = setup(p);
        let id = named(&mut g, p, FRONT, Zone::Hand);
        assert_eq!(
            g.state.objects[id as usize].card.identity(),
            "Brigid, Clachan's Heart // Brigid, Doun's Mind"
        );
        g.state.players[p.index()].mana = [1, 0, 0, 0, 0, 2];
        cast(&mut g, id, None, &[]);
        settle(&mut g);
        assert_eq!(kithkin_count(&g), 1);
        assert_eq!(
            g.stats(id),
            Stats {
                power: 3,
                toughness: 2
            }
        );
        assert_eq!(g.colors(id), 1);
        let reference = g.object_ref(id);
        g.state.players[p.index()].mana = [0, 0, 0, 0, 1, 0];
        transform_paid(&mut g, 4);
        assert_eq!(g.object_ref(id), reference);
        assert_eq!(g.state.objects[id as usize].card.name(), BACK);
        assert_eq!(g.colors(id), 16);
        assert_eq!(kithkin_count(&g), 1, "transforming does not enter");
        assert!(g.state.objects[id as usize].summoning_sick);
        assert_eq!(g.object_mana_value(id), 3);
        g.state.players[p.index()].mana = [1, 0, 0, 0, 0, 0];
        transform_paid(&mut g, 0);
        assert_eq!(g.state.objects[id as usize].card.name(), FRONT);
        assert_eq!(kithkin_count(&g), 2, "front transform trigger");
        g.begin_step(Step::Main1);
        payment(&mut g);
        checked(&mut g, Action::DeclineResolutionMana);
        settle(&mut g);
        assert_eq!(g.state.objects[id as usize].card.name(), FRONT);
    }
}
#[test]
fn ecl_transform_brigid_mana_is_one_color_from_other_current_controlled_creatures() {
    for p in [Player::P0, Player::P1] {
        for color in [0, 4] {
            let mut g = setup(p);
            let id = named(&mut g, p, FRONT, Zone::Battlefield);
            named(&mut g, p, "Bear Cub", Zone::Battlefield);
            named(&mut g, p, "Chomping Changeling", Zone::Battlefield);
            named(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
            named(&mut g, p, "Bear Cub", Zone::Hand);
            transform_paid(&mut g, 4);
            g.state.players[p.index()].mana = [0; 6];
            let mut production = [0; 6];
            production[color] = 2;
            let action = Action::AnnounceMana {
                card: id,
                ability: 0,
                counter_payment: Counters::default(),
                production,
            };
            checked(&mut g, action);
            checked(&mut g, Action::PayCosts { payment: [0; 6] });
            assert!(g.state.objects[id as usize].tapped);
            assert_eq!(g.state.players[p.index()].mana, production);
            assert!(
                !g.legal_actions()
                    .iter()
                    .any(|a| matches!(a,Action::AnnounceMana{card,..} if *card==id))
            );
        }
    }
}
#[test]
fn ecl_transform_brigid_preserves_counters_damage_growth_and_attachments() {
    for p in [Player::P0, Player::P1] {
        let mut g = setup(p);
        let id = named(&mut g, p, FRONT, Zone::Battlefield);
        // Use a paid Aura with no ability removal so both face changes remain legal.
        let aura = named(&mut g, p, "Gilt-Leaf's Embrace", Zone::Hand);
        cast(&mut g, aura, None, &[Target::Card(id)]);
        settle(&mut g);
        g.add_counter(id, CounterKind::PlusOne, 1);
        g.state.objects[id as usize].damage = 1;
        g.state.objects[id as usize].growth = Stats {
            power: 2,
            toughness: 2,
        };
        let reference = g.object_ref(id);
        let stats = g.stats(id);
        transform_paid(&mut g, 4);
        assert_eq!(g.stats(id), stats);
        assert_eq!(g.state.objects[id as usize].damage, 1);
        assert_eq!(g.counter_count(id, CounterKind::PlusOne), 1);
        assert_eq!(g.state.objects[aura as usize].attached_to, Some(reference));
        assert_eq!(g.object_ref(id), reference);
    }
}
#[test]
fn ecl_transform_brigid_blink_resets_front_without_rebinding_old_trigger() {
    for p in [Player::P0, Player::P1] {
        let mut g = setup(p);
        let id = named(&mut g, p, FRONT, Zone::Battlefield);
        transform_paid(&mut g, 4);
        let old = g.object_ref(id);
        g.begin_step(Step::Main1);
        g.prepare_triggers();
        let blink = named(&mut g, p, "Personify", Zone::Hand);
        cast(&mut g, blink, None, &[Target::Card(id)]);
        payment(&mut g);
        checked(
            &mut g,
            Action::PayResolutionMana {
                payment: [1, 0, 0, 0, 0, 0],
            },
        );
        settle(&mut g);
        assert_ne!(g.object_ref(id), old);
        assert_eq!(g.state.objects[id as usize].card.name(), FRONT);
        assert_eq!(kithkin_count(&g), 1);
        assert!(
            g.observe(p)
                .objects
                .iter()
                .filter_map(|o| o.face.as_ref())
                .all(|face| face.transforms == 0)
        );
        let zone = g.move_object_raw(id, Zone::Graveyard);
        g.finish_zone_events(&[zone], &[]);
        assert_eq!(g.state.objects[id as usize].card.name(), FRONT);
    }
}
#[test]
fn ecl_transform_brigid_only_own_first_main_and_available_trigger() {
    for p in [Player::P0, Player::P1] {
        let mut g = setup(p);
        let id = named(&mut g, p, FRONT, Zone::Battlefield);
        g.state.active = p.other();
        g.begin_step(Step::Main1);
        assert!(g.state.pending_triggers.is_empty());
        g.state.active = p;
        g.begin_step(Step::Main2);
        assert!(g.state.pending_triggers.is_empty());
        let stop = named(&mut g, p, "Stop Cold", Zone::Hand);
        cast(&mut g, stop, None, &[Target::Card(id)]);
        settle(&mut g);
        g.begin_step(Step::Main1);
        g.prepare_triggers();
        assert!(g.state.stack.is_empty());
        assert_eq!(g.state.objects[id as usize].card.name(), FRONT);
    }
}
#[test]
fn ecl_transform_history_rejects_older_trigger_even_after_two_face_changes() {
    for p in [Player::P0, Player::P1] {
        let mut g = setup(p);
        let id = named(&mut g, p, FRONT, Zone::Battlefield);
        // Explicit duplicate-trigger fixture isolates CR701.27f before a trigger doubler is admitted.
        let view = g.object_view(id);
        assert!(g.queue_trigger(&view, 1));
        assert!(g.queue_trigger(&view, 1));
        payment(&mut g);
        checked(
            &mut g,
            Action::PayResolutionMana {
                payment: [0, 0, 0, 0, 1, 0],
            },
        );
        settle_until_priority(&mut g);
        assert_eq!(g.state.objects[id as usize].card.name(), BACK);
        g.transform_permanent(g.object_ref(id));
        assert_eq!(g.state.objects[id as usize].card.name(), FRONT);
        payment(&mut g); // the new token trigger resolves before the older transform ability
        checked(
            &mut g,
            Action::PayResolutionMana {
                payment: [0, 0, 0, 0, 1, 0],
            },
        );
        settle(&mut g);
        assert_eq!(g.state.objects[id as usize].card.name(), FRONT);
    }
}
fn settle_until_priority(g: &mut Game) {
    assert_eq!(g.state.pending, Pending::Priority);
    assert!(g.state.resolving.is_none());
}
#[test]
fn ecl_transform_copy_of_back_face_has_both_faces_and_its_front_mana_value() {
    for p in [Player::P0, Player::P1] {
        let mut g = setup(p);
        let id = named(&mut g, p, FRONT, Zone::Battlefield);
        transform_paid(&mut g, 4);
        let recipe = g.copiable_recipe(g.object_ref(id));
        g.stage_copy_creation(p.other(), recipe, 1);
        settle(&mut g);
        let copy = g.state.copy_recipes.as_ref().unwrap()[0].object.card;
        assert!(g.state.objects[copy as usize].is_copy_token());
        assert_eq!(g.state.objects[copy as usize].card.name(), BACK);
        assert_eq!(g.mana_value(copy), 3);
        g.state.active = p.other();
        g.state.priority = p.other();
        transform_paid(&mut g, 0);
        assert_eq!(g.state.objects[copy as usize].card.name(), FRONT);
        assert_eq!(
            g.copiable_recipe(g.object_ref(copy)).definition.name(),
            FRONT
        );
        assert_eq!(kithkin_count(&g), 1);
    }
}
#[test]
fn ecl_transform_dynamic_mana_pays_a_real_spell_and_zero_still_can_tap() {
    for p in [Player::P0, Player::P1] {
        let mut g = setup(p);
        let id = named(&mut g, p, FRONT, Zone::Battlefield);
        transform_paid(&mut g, 4);
        g.state.players[p.index()].mana = [0; 6];
        checked(
            &mut g,
            Action::AnnounceMana {
                card: id,
                ability: 0,
                counter_payment: Counters::default(),
                production: [0; 6],
            },
        );
        checked(&mut g, Action::PayCosts { payment: [0; 6] });
        assert!(g.object_view(id).tapped);
        g.state.objects[id as usize].tapped = false;
        named(&mut g, p, "Bear Cub", Zone::Battlefield);
        named(&mut g, p, "Bear Cub", Zone::Battlefield);
        let draw = named(&mut g, p, "Divination", Zone::Hand);
        g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 0];
        checked(&mut g, Action::AnnounceCast { card: draw });
        let mixed = Action::ActivateMana {
            card: id,
            ability: 0,
            payment: [0; 6],
            counter_payment: Counters::default(),
            production: [1, 0, 0, 0, 1, 0],
        };
        let before = g.snapshot();
        assert!(g.apply(p, mixed).is_err());
        assert_eq!(g.snapshot(), before);
        checked(
            &mut g,
            Action::ActivateMana {
                card: id,
                ability: 0,
                payment: [0; 6],
                counter_payment: Counters::default(),
                production: [2, 0, 0, 0, 0, 0],
            },
        );
        checked(
            &mut g,
            Action::PayCosts {
                payment: [2, 1, 0, 0, 0, 0],
            },
        );
        settle(&mut g);
        assert_eq!(g.state.objects[draw as usize].zone, Zone::Graveyard);
        assert!(g.object_view(id).tapped);
    }
}
#[test]
fn ecl_transform_back_faces_are_never_separate_deck_cards() {
    let back = Card::from_name(BACK).unwrap();
    assert!(!back.is_standard_legal());
    assert!(!Card::ALL.contains(&back));
    assert!(matches!(
        Game::new(Config {
            decks: [vec![back; 60], vec![Card::Forest; 60]],
            seed: 0,
            starting_player: Player::P0,
            deck_rules: DeckRules::Freeform
        }),
        Err(Error::InvalidDeck(_))
    ));
}
const ASHLING: &str = "Ashling, Rekindled";
fn until_effect(g: &mut Game) {
    g.prepare_triggers();
    for _ in 0..60 {
        if matches!(
            g.state.pending,
            Pending::EffectChoice { .. } | Pending::EffectMana { .. }
        ) {
            return;
        }
        let a = if g.state.pending == Pending::Priority {
            Action::Pass
        } else {
            g.legal_actions()
                .into_iter()
                .find(|a| matches!(a, Action::PutTrigger { .. }))
                .unwrap()
        };
        checked(g, a);
    }
    panic!("missing effect decision");
}
fn ashling_back_mana(g: &mut Game, color: usize) {
    g.begin_step(Step::Main1);
    payment(g);
    checked(
        g,
        Action::PayResolutionMana {
            payment: [0, 1, 0, 0, 0, 0],
        },
    );
    until_effect(g);
    let mut production = [0; 6];
    production[color] = 2;
    assert!(!g.legal_actions().contains(&Action::ChooseMana {
        production: [1, 1, 0, 0, 0, 0]
    }));
    assert!(!g.legal_actions().contains(&Action::ChooseMana {
        production: [0, 0, 0, 0, 0, 2]
    }));
    checked(g, Action::ChooseMana { production });
    settle(g);
}
#[test]
fn ecl_transform_ashling_paid_entry_optional_discard_is_private_and_draws_only_after_payment() {
    for p in [Player::P0, Player::P1] {
        for pay in [false, true] {
            let mut g = setup(p);
            let id = named(&mut g, p, ASHLING, Zone::Hand);
            let fodder = named(&mut g, p, "Island", Zone::Hand);
            let top = named(&mut g, p, "Forest", Zone::Library);
            g.state.players[p.index()].mana = [0, 0, 0, 1, 0, 1];
            cast(&mut g, id, None, &[]);
            until_effect(&mut g);
            assert!(g.observe(p).effect_choice.is_some());
            assert!(g.observe(p.other()).effect_choice.is_none());
            if pay {
                checked(&mut g, Action::Discard { card: fodder });
            } else {
                checked(&mut g, Action::DeclineEffectPayment);
            }
            settle(&mut g);
            assert_eq!(
                g.state.objects[fodder as usize].zone,
                if pay { Zone::Graveyard } else { Zone::Hand }
            );
            assert_eq!(
                g.state.objects[top as usize].zone,
                if pay { Zone::Hand } else { Zone::Library }
            );
            assert_eq!(
                g.stats(id),
                Stats {
                    power: 1,
                    toughness: 3
                }
            );
        }
    }
}
#[test]
fn ecl_transform_ashling_back_generates_two_of_each_single_color_with_owned_restriction() {
    for p in [Player::P0, Player::P1] {
        for color in 0..5 {
            let mut g = setup(p);
            let id = named(&mut g, p, ASHLING, Zone::Battlefield);
            g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 0];
            ashling_back_mana(&mut g, color);
            assert_eq!(
                g.state.objects[id as usize].card.name(),
                "Ashling, Rimebound"
            );
            assert_eq!(g.object_mana_value(id), 2);
            let mut expected = [0; 6];
            expected[color] = 2;
            assert_eq!(g.state.players[p.index()].mana, expected);
            let lot = &g.observe(p).mana_lots[0];
            assert_eq!(
                lot.restriction,
                ManaRestrictionView::SpellManaValueAtLeast(4)
            );
            assert_eq!(lot.amounts, expected);
            assert_eq!(g.colors(id), 2);
            // The resulting restriction cannot pay another resolution-time transform cost.
            g.begin_step(Step::Main1);
            payment(&mut g);
            assert!(
                !g.legal_actions()
                    .iter()
                    .any(|a| matches!(a, Action::PayResolutionMana { .. }))
            );
            checked(&mut g, Action::DeclineResolutionMana);
            until_effect(&mut g);
            checked(
                &mut g,
                Action::ChooseMana {
                    production: expected,
                },
            );
            settle(&mut g);
            assert_eq!(g.state.players[p.index()].mana[color], 4);
            assert_eq!(
                g.state.objects[id as usize].card.name(),
                "Ashling, Rimebound"
            );
        }
    }
}
#[test]
fn ecl_transform_ashling_mana_survives_source_departure_but_only_casts_mv_four_spells() {
    for p in [Player::P0, Player::P1] {
        let mut g = setup(p);
        let id = named(&mut g, p, ASHLING, Zone::Battlefield);
        g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 0];
        ashling_back_mana(&mut g, 3);
        let event = g.move_object_raw(id, Zone::Graveyard);
        g.finish_zone_events(&[event], &[]);
        assert_eq!(g.state.objects[id as usize].card.name(), ASHLING);
        g.state.players[p.index()].mana[5] = 2;
        let low = named(&mut g, p, "Goblin Piker", Zone::Hand);
        let four = named(&mut g, p, "Hill Giant", Zone::Hand);
        assert!(
            !g.legal_actions()
                .contains(&Action::AnnounceCast { card: low })
        );
        let before = g.snapshot();
        assert!(g.apply(p, Action::AnnounceCast { card: low }).is_err());
        assert_eq!(g.snapshot(), before);
        cast(&mut g, four, None, &[]);
        settle(&mut g);
        assert!(g.on_battlefield(four));
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    }
}
#[test]
fn ecl_transform_ashling_x_spell_interval_crosses_mana_value_threshold_exactly() {
    for p in [Player::P0, Player::P1] {
        let mut g = setup(p);
        named(&mut g, p, ASHLING, Zone::Battlefield);
        g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 0];
        ashling_back_mana(&mut g, 4);
        // Ordinary green + generic pay X0..1; restricted green unlocks X3, leaving X2 illegal.
        g.state.players[p.index()].mana[5] = 1;
        g.state.players[p.index()].mana[4] += 1;
        let scourge = named(&mut g, p, "Wildwood Scourge", Zone::Hand);
        checked(&mut g, Action::AnnounceCast { card: scourge });
        assert_eq!(
            g.x_choice().unwrap().intervals,
            vec![
                XInterval {
                    minimum: 0,
                    maximum: 1
                },
                XInterval {
                    minimum: 3,
                    maximum: 3
                }
            ]
        );
        checked(&mut g, Action::ChooseX { value: 3 });
        for _ in 0..10 {
            if g.state.announcing.is_none() {
                break;
            }
            let actions = g.legal_actions();
            let a = if actions.contains(&Action::ChooseTarget {
                target: Target::Player(p.other()),
            }) {
                Action::ChooseTarget {
                    target: Target::Player(p.other()),
                }
            } else {
                actions
                    .into_iter()
                    .find(|a| matches!(a, Action::FinishTargets | Action::PayCosts { .. }))
                    .unwrap()
            };
            checked(&mut g, a);
        }
        assert_eq!(g.state.stack.last().unwrap().mana_value(), 4);
        settle(&mut g);
        assert_eq!(g.counter_count(scourge, CounterKind::PlusOne), 3);
        assert_eq!(
            g.stats(scourge),
            Stats {
                power: 3,
                toughness: 3
            }
        );
    }
}
#[test]
fn ecl_transform_ashling_return_to_front_loots_and_mana_trigger_works_after_face_changes() {
    for p in [Player::P0, Player::P1] {
        let mut g = setup(p);
        let id = named(&mut g, p, ASHLING, Zone::Battlefield);
        g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 0];
        ashling_back_mana(&mut g, 4);
        let fodder = named(&mut g, p, "Island", Zone::Hand);
        let top = named(&mut g, p, "Forest", Zone::Library);
        g.state.players[p.index()].mana[3] = 1;
        g.begin_step(Step::Main1);
        payment(&mut g);
        checked(
            &mut g,
            Action::PayResolutionMana {
                payment: [0, 0, 0, 1, 0, 0],
            },
        );
        until_effect(&mut g);
        checked(&mut g, Action::Discard { card: fodder });
        until_effect(&mut g);
        checked(
            &mut g,
            Action::ChooseMana {
                production: [0, 0, 0, 0, 2, 0],
            },
        );
        settle(&mut g);
        assert_eq!(g.state.objects[id as usize].card.name(), ASHLING);
        assert_eq!(g.state.objects[top as usize].zone, Zone::Hand);
        assert_eq!(g.state.players[p.index()].mana[4], 4);
    }
}
const TRYSTAN: &str = "Trystan, Callous Cultivator";
fn mill_three(g: &mut Game, p: Player, elf: bool) -> [CardId; 3] {
    [
        named(
            g,
            p,
            if elf { "Nameless Inversion" } else { "Island" },
            Zone::Library,
        ),
        named(g, p, "Forest", Zone::Library),
        named(g, p, "Bear Cub", Zone::Library),
    ]
}
#[test]
fn ecl_transform_trystan_paid_front_mills_before_testing_owned_elf_cards() {
    for p in [Player::P0, Player::P1] {
        for elf in [false, true] {
            let mut g = setup(p);
            let milled = mill_three(&mut g, p, elf);
            named(&mut g, p.other(), "Llanowar Elves", Zone::Graveyard);
            named(&mut g, p, "Llanowar Elves", Zone::Hand);
            let id = named(&mut g, p, TRYSTAN, Zone::Hand);
            g.state.players[p.index()].mana = [0, 0, 0, 0, 1, 2];
            cast(&mut g, id, None, &[]);
            settle(&mut g);
            for card in milled {
                assert_eq!(g.state.objects[card as usize].zone, Zone::Graveyard);
            }
            assert_eq!(g.state.players[p.index()].life, if elf { 22 } else { 20 });
            assert_eq!(
                g.stats(id),
                Stats {
                    power: 3,
                    toughness: 4
                }
            );
            assert!(g.keywords(id).contains(Keywords::DEATHTOUCH));
            assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        }
    }
}
#[test]
fn ecl_transform_trystan_back_optional_non_target_elf_card_exile_follows_mill() {
    for p in [Player::P0, Player::P1] {
        for pay in [false, true] {
            let mut g = setup(p);
            let id = named(&mut g, p, TRYSTAN, Zone::Battlefield);
            let milled = mill_three(&mut g, p, true);
            let prior = named(&mut g, p, "Llanowar Elves", Zone::Graveyard);
            let foe = named(&mut g, p.other(), "Llanowar Elves", Zone::Graveyard);
            g.begin_step(Step::Main1);
            payment(&mut g);
            checked(
                &mut g,
                Action::PayResolutionMana {
                    payment: [0, 0, 1, 0, 0, 0],
                },
            );
            until_effect(&mut g);
            assert_eq!(
                g.state.objects[id as usize].card.name(),
                "Trystan, Penitent Culler"
            );
            assert!(
                g.observe(p.other()).effect_choice.is_some(),
                "graveyard cost choices are public"
            );
            for card in milled {
                assert_eq!(g.state.objects[card as usize].zone, Zone::Graveyard);
            }
            assert!(
                g.legal_actions().contains(&Action::Sacrifice {
                    object: g.object_ref(prior)
                }),
                "not limited to the newly milled batch"
            );
            let before = g.snapshot();
            assert!(
                g.apply(
                    p,
                    Action::Sacrifice {
                        object: g.object_ref(foe)
                    }
                )
                .is_err()
            );
            assert_eq!(g.snapshot(), before);
            assert!(!g.legal_actions().contains(&Action::Sacrifice {
                object: g.object_ref(milled[1])
            }));
            if pay {
                let object = g.object_ref(milled[0]);
                checked(&mut g, Action::Sacrifice { object });
            } else {
                checked(&mut g, Action::DeclineEffectPayment);
            }
            settle(&mut g);
            assert_eq!(
                g.state.objects[milled[0] as usize].zone,
                if pay { Zone::Exile } else { Zone::Graveyard }
            );
            assert_eq!(
                g.state.players[p.other().index()].life,
                if pay { 18 } else { 20 }
            );
            assert_eq!(g.state.players[p.index()].life, 20);
            assert!(g.keywords(id).contains(Keywords::DEATHTOUCH));
        }
    }
}
#[test]
fn ecl_transform_trystan_back_without_elf_does_not_drain_and_front_transformation_mills_again() {
    for p in [Player::P0, Player::P1] {
        let mut g = setup(p);
        let id = named(&mut g, p, TRYSTAN, Zone::Battlefield);
        let first = mill_three(&mut g, p, false);
        transform_paid(&mut g, 2);
        assert_eq!(g.state.players[p.other().index()].life, 20);
        assert_eq!(
            g.state.objects[id as usize].card.name(),
            "Trystan, Penitent Culler"
        );
        for card in first {
            assert_eq!(g.state.objects[card as usize].zone, Zone::Graveyard);
        }
        let second = mill_three(&mut g, p, true);
        let reference = g.object_ref(id);
        transform_paid(&mut g, 4);
        assert_eq!(g.object_ref(id), reference);
        assert_eq!(g.state.objects[id as usize].card.name(), TRYSTAN);
        assert_eq!(g.state.players[p.index()].life, 22);
        for card in second {
            assert_eq!(g.state.objects[card as usize].zone, Zone::Graveyard);
        }
    }
}
#[test]
fn ecl_transform_trystan_back_trigger_survives_paid_bounce_and_exile_cost_rejects_tokens() {
    for p in [Player::P0, Player::P1] {
        let mut g = setup(p);
        let id = named(&mut g, p, TRYSTAN, Zone::Battlefield);
        let milled = mill_three(&mut g, p, true);
        g.begin_step(Step::Main1);
        payment(&mut g);
        checked(
            &mut g,
            Action::PayResolutionMana {
                payment: [0, 0, 1, 0, 0, 0],
            },
        );
        let bounce = named(&mut g, p, "Unsummon", Zone::Hand);
        cast(&mut g, bounce, None, &[Target::Card(id)]);
        until_effect(&mut g);
        assert_eq!(g.state.objects[id as usize].zone, Zone::Hand);
        assert_eq!(g.state.objects[id as usize].card.name(), TRYSTAN);
        let token = Card::catalogue()
            .find(|c| c.is_token() && c.has_subtype("Elf"))
            .unwrap();
        // Explicit pre-SBA fixture isolates the cost's card-only restriction.
        let token = crate::ecl_scenarios::spawn(&mut g, p, token, Zone::Graveyard);
        assert!(!g.legal_actions().contains(&Action::Sacrifice {
            object: g.object_ref(token)
        }));
        let object = g.object_ref(milled[0]);
        checked(&mut g, Action::Sacrifice { object });
        settle(&mut g);
        assert_eq!(g.state.players[p.other().index()].life, 18);
        assert_eq!(g.state.objects[id as usize].zone, Zone::Hand);
    }
}
#[test]
fn ecl_transform_trystan_copy_enters_back_without_transform_mill_or_exile_trigger() {
    for p in [Player::P0, Player::P1] {
        let mut g = setup(p);
        let id = named(&mut g, p, TRYSTAN, Zone::Battlefield);
        transform_paid(&mut g, 2);
        let library = mill_three(&mut g, p.other(), true);
        let recipe = g.copiable_recipe(g.object_ref(id));
        g.stage_copy_creation(p.other(), recipe, 1);
        settle(&mut g);
        for card in library {
            assert_eq!(g.state.objects[card as usize].zone, Zone::Library);
        }
        assert_eq!(g.state.players[p.index()].life, 20);
        let copy = g.state.copy_recipes.as_ref().unwrap()[0].object.card;
        assert_eq!(
            g.state.objects[copy as usize].card.name(),
            "Trystan, Penitent Culler"
        );
        assert_eq!(g.mana_value(copy), 3);
        assert!(g.keywords(copy).contains(Keywords::DEATHTOUCH));
    }
}
const EIRDU: &str = "Eirdu, Carrier of Dawn";
const ISILU: &str = "Isilu, Carrier of Twilight";
fn murder(g: &mut Game, p: Player, victim: CardId) {
    let spell = named(g, p, "Murder", Zone::Hand);
    cast(g, spell, None, &[Target::Card(victim)]);
    settle(g);
}
#[test]
fn ecl_transform_eirdu_paid_faces_and_creature_convoke_from_summoning_sick_sources() {
    for p in [Player::P0, Player::P1] {
        let mut g = setup(p);
        let god = named(&mut g, p, EIRDU, Zone::Hand);
        g.state.players[p.index()].mana = [2, 0, 0, 0, 0, 3];
        cast(&mut g, god, None, &[]);
        settle(&mut g);
        assert_eq!(
            g.stats(god),
            Stats {
                power: 5,
                toughness: 5
            }
        );
        assert!(
            g.keywords(god)
                .contains(Keywords::FLYING.union(Keywords::LIFELINK))
        );
        let elf = named(&mut g, p, "Llanowar Elves", Zone::Battlefield);
        let hill = named(&mut g, p, "Hill Giant", Zone::Battlefield);
        let spell = named(&mut g, p, "Great Forest Druid", Zone::Hand);
        g.state.players[p.index()].mana = [0; 6];
        checked(&mut g, Action::AnnounceCast { card: spell });
        checked(&mut g, Action::BeginConvoke);
        for (id, contribution) in [
            (god, ConvokeContribution::Generic),
            (elf, ConvokeContribution::Green),
        ] {
            let object = g.object_ref(id);
            checked(
                &mut g,
                Action::ChooseConvoker {
                    object,
                    contribution,
                },
            );
        }
        let pay = g
            .legal_actions()
            .into_iter()
            .find(|a| matches!(a, Action::PayCosts { .. }))
            .unwrap();
        checked(&mut g, pay);
        settle(&mut g);
        assert_eq!(g.object_view(spell).zone, Zone::Battlefield);
        assert!(
            g.object_view(god).tapped && g.object_view(elf).tapped && !g.object_view(hill).tapped
        );
        g.state.players[p.index()].mana = [0, 0, 1, 0, 0, 0];
        transform_paid(&mut g, 2);
        assert_eq!(g.state.objects[god as usize].card.name(), ISILU);
        assert_eq!(g.colors(god), 4);
        assert_eq!(g.mana_value(god), 5);
        g.state.players[p.index()].mana = [1, 0, 0, 0, 0, 0];
        transform_paid(&mut g, 0);
        assert_eq!(g.state.objects[god as usize].card.name(), EIRDU);
    }
}
#[test]
fn ecl_transform_eirdu_grant_excludes_noncreatures_opponents_and_blanked_provider() {
    for p in [Player::P0, Player::P1] {
        let mut g = setup(p);
        let god = named(&mut g, p, EIRDU, Zone::Battlefield);
        assert!(rustmage_core::engine::convoke::available(
            &g,
            p,
            Card::from_name("Great Forest Druid").unwrap(),
            false,
        ));
        assert!(!rustmage_core::engine::convoke::available(
            &g,
            p.other(),
            Card::from_name("Great Forest Druid").unwrap(),
            false,
        ));
        assert!(!rustmage_core::engine::convoke::available(
            &g,
            p,
            Card::from_name("Divination").unwrap(),
            false,
        ));
        let aura = named(&mut g, p, "Noggle the Mind", Zone::Hand);
        cast(&mut g, aura, None, &[Target::Card(god)]);
        settle(&mut g);
        assert!(!rustmage_core::engine::convoke::available(
            &g,
            p,
            Card::from_name("Great Forest Druid").unwrap(),
            false,
        ));
        let creature = named(&mut g, p, "Great Forest Druid", Zone::Hand);
        g.state.players[p.index()].mana = [0; 6];
        assert!(
            !g.legal_actions()
                .contains(&Action::AnnounceCast { card: creature })
        );
        assert!(
            rustmage_core::engine::convoke::available(
                &g,
                p,
                Card::from_name("Harmonized Crescendo").unwrap(),
                false,
            ),
            "intrinsic convoke remains"
        );
    }
}
#[test]
fn ecl_transform_isilu_persist_uses_owner_and_minus_counter_prevents_second_return() {
    for p in [Player::P0, Player::P1] {
        let mut g = setup(p);
        named(&mut g, p, ISILU, Zone::Battlefield);
        let creature = named(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        g.state.objects[creature as usize].controller = p;
        let old = g.object_ref(creature);
        murder(&mut g, p, creature);
        assert_eq!(g.object_view(creature).zone, Zone::Battlefield);
        assert_ne!(g.object_ref(creature), old);
        assert_eq!(g.object_view(creature).controller, p.other());
        assert_eq!(g.object_view(creature).counters.minus_one, 1);
        assert!(!g.object_view(creature).tapped);
        assert_eq!(
            g.stats(creature),
            Stats {
                power: 2,
                toughness: 2
            }
        );
        g.state.objects[creature as usize].controller = p;
        murder(&mut g, p, creature);
        assert_eq!(g.object_view(creature).zone, Zone::Graveyard);
    }
}
#[test]
fn ecl_transform_isilu_simultaneous_deaths_preserve_grant_and_exclude_self_tokens_opponents() {
    for p in [Player::P0, Player::P1] {
        let mut g = setup(p);
        let god = named(&mut g, p, ISILU, Zone::Battlefield);
        let yours = named(&mut g, p, "Hill Giant", Zone::Battlefield);
        let theirs = named(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        let token = crate::ecl_scenarios::spawn(
            &mut g,
            p,
            Card::from_name("@token/c48e9e904360e4cee1deeed8").unwrap(),
            Zone::Battlefield,
        );
        let wrath = named(&mut g, p, "Day of Judgment", Zone::Hand);
        cast(&mut g, wrath, None, &[]);
        settle(&mut g);
        assert_eq!(g.object_view(yours).zone, Zone::Battlefield);
        assert_eq!(g.object_view(yours).counters.minus_one, 1);
        assert_eq!(g.object_view(god).zone, Zone::Graveyard);
        assert_eq!(g.state.objects[god as usize].card.name(), EIRDU);
        assert_eq!(g.object_view(theirs).zone, Zone::Graveyard);
        assert_eq!(g.object_view(token).zone, Zone::Outside);
    }
}
#[test]
fn ecl_transform_isilu_blanked_recipient_or_grantor_cannot_persist() {
    for blank_grantor in [false, true] {
        let mut g = setup(Player::P0);
        let god = named(&mut g, Player::P0, ISILU, Zone::Battlefield);
        let creature = named(&mut g, Player::P0, "Hill Giant", Zone::Battlefield);
        let aura = named(&mut g, Player::P0, "Noggle the Mind", Zone::Hand);
        cast(
            &mut g,
            aura,
            None,
            &[Target::Card(if blank_grantor { god } else { creature })],
        );
        settle(&mut g);
        murder(&mut g, Player::P0, creature);
        assert_eq!(g.object_view(creature).zone, Zone::Graveyard);
    }
}
#[test]
fn ecl_transform_isilu_persist_departure_lki_retains_minus_before_sba_counter_cancellation() {
    let mut g = setup(Player::P0);
    named(&mut g, Player::P0, ISILU, Zone::Battlefield);
    let creature = named(&mut g, Player::P0, "Hill Giant", Zone::Battlefield);
    g.state.objects[creature as usize].counters.plus_one = 1;
    g.state.objects[creature as usize].counters.minus_one = 1;
    g.state.objects[creature as usize].damage = 10;
    g.state_based_actions();
    settle(&mut g);
    assert_eq!(g.object_view(creature).zone, Zone::Graveyard);
}
#[test]
fn ecl_transform_eirdu_behold_cost_witness_can_also_convoke_before_reveal_payment() {
    for p in [Player::P0, Player::P1] {
        let mut g = setup(p);
        let god = named(&mut g, p, EIRDU, Zone::Battlefield);
        let elf = named(&mut g, p, "Llanowar Elves", Zone::Battlefield);
        let spell = named(&mut g, p, "Lys Alana Dignitary", Zone::Hand);
        g.state.players[p.index()].mana = [0; 6];
        checked(&mut g, Action::AnnounceCast { card: spell });
        checked(&mut g, Action::ChooseSpellCost { cost: 0 });
        checked(&mut g, Action::BeginConvoke);
        let clauses = &g
            .state
            .announcing
            .as_ref()
            .unwrap()
            .cast_costs
            .as_ref()
            .unwrap()
            .clauses;
        let mana = clauses
            .iter()
            .position(|row| row.clause == CastCostClause::Mana)
            .unwrap() as u16;
        let additional = clauses
            .iter()
            .position(|row| row.clause == CastCostClause::Additional)
            .unwrap() as u16;
        checked(&mut g, Action::ChooseCastCost { clause: mana });
        for (id, contribution) in [
            (god, ConvokeContribution::Generic),
            (elf, ConvokeContribution::Green),
        ] {
            let object = g.object_ref(id);
            checked(
                &mut g,
                Action::ChooseConvoker {
                    object,
                    contribution,
                },
            );
        }
        checked(&mut g, Action::PayCosts { payment: [0; 6] });
        checked(&mut g, Action::ChooseCastCost { clause: additional });
        let object = g.object_ref(elf);
        checked(&mut g, Action::ChooseAdditionalCost { object });
        settle(&mut g);
        assert_eq!(g.object_view(spell).zone, Zone::Battlefield);
        assert!(g.object_view(elf).tapped);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    }
}

const SYGG_FRONT: &str = "Sygg, Wanderwine Wisdom";
const SYGG_BACK: &str = "Sygg, Wanderbrine Shield";
fn sygg_libraries(g: &mut Game) {
    for p in [Player::P0, Player::P1] {
        for _ in 0..12 {
            named(g, p, "Forest", Zone::Library);
        }
    }
}
fn sygg_target(g: &mut Game, target: CardId) {
    for _ in 0..40 {
        if matches!(g.state.pending, Pending::Targets { .. }) {
            checked(
                g,
                Action::ChooseTarget {
                    target: Target::Card(target),
                },
            );
            if g.legal_actions().contains(&Action::FinishTargets) {
                checked(g, Action::FinishTargets);
            }
            settle(g);
            return;
        }
        let action = if g.state.pending == Pending::Priority {
            Action::Pass
        } else {
            g.legal_actions()
                .into_iter()
                .find(|a| matches!(a, Action::PutTrigger { .. }))
                .unwrap()
        };
        checked(g, action);
    }
    panic!("Sygg target trigger missing");
}
fn sygg_flip(g: &mut Game, color: usize, target: CardId) {
    g.begin_step(Step::Main1);
    payment(g);
    let mut mana = [0; 6];
    mana[color] = 1;
    checked(g, Action::PayResolutionMana { payment: mana });
    sygg_target(g, target);
}
#[test]
fn ecl_transform_sygg_paid_front_grants_opponent_draw_and_survives_grantor_departure() {
    for p in [Player::P0, Player::P1] {
        let mut g = setup(p);
        sygg_libraries(&mut g);
        let recipient = named(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        let sygg = named(&mut g, p, SYGG_FRONT, Zone::Hand);
        cast(&mut g, sygg, None, &[]);
        sygg_target(&mut g, recipient);
        assert!(g.keywords(sygg).contains(Keywords::CANT_BE_BLOCKED));
        assert_eq!(
            g.stats(sygg),
            Stats {
                power: 2,
                toughness: 2
            }
        );
        let bounce = named(&mut g, p, "Unsummon", Zone::Hand);
        cast(&mut g, bounce, None, &[Target::Card(sygg)]);
        settle(&mut g);
        let before = g.state.players[p.other().index()].library.len();
        let own = g.state.players[p.index()].library.len();
        g.apply_damage_batch(&[DamageEvent {
            source: g.damage_source(recipient),
            target: Target::Player(p),
            amount: 1,
            combat: true,
            preventable: true,
        }]);
        settle(&mut g);
        assert_eq!(g.state.players[p.other().index()].library.len(), before - 1);
        assert_eq!(g.state.players[p.index()].library.len(), own);
    }
}
#[test]
fn ecl_transform_sygg_granted_damage_requires_player_or_planeswalker_and_each_instance_triggers() {
    let p = Player::P0;
    let mut g = setup(p);
    sygg_libraries(&mut g);
    let creature = named(&mut g, p, "Hill Giant", Zone::Battlefield);
    let sygg = named(&mut g, p, SYGG_FRONT, Zone::Hand);
    cast(&mut g, sygg, None, &[]);
    sygg_target(&mut g, creature);
    // Another front-face transformation adds a distinct removable grant.
    sygg_flip(&mut g, 0, sygg);
    sygg_flip(&mut g, 1, creature);
    let walker = named(
        &mut g,
        p.other(),
        "Ajani, Caller of the Pride",
        Zone::Battlefield,
    );
    let other = named(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let source = g.damage_source(creature);
    let before = g.state.players[p.index()].library.len();
    g.apply_damage_batch(&[
        DamageEvent {
            source,
            target: Target::Card(other),
            amount: 1,
            combat: true,
            preventable: true,
        },
        DamageEvent {
            source,
            target: Target::Player(p.other()),
            amount: 1,
            combat: false,
            preventable: true,
        },
    ]);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].library.len(), before);
    g.apply_damage_batch(&[
        DamageEvent {
            source,
            target: Target::Card(walker),
            amount: 1,
            combat: true,
            preventable: true,
        },
        DamageEvent {
            source,
            target: Target::Player(p.other()),
            amount: 1,
            combat: true,
            preventable: true,
        },
    ]);
    settle(&mut g);
    assert_eq!(
        g.state.players[p.index()].library.len(),
        before - 4,
        "two instances, each player/walker event"
    );
    let blank = named(&mut g, p, "Noggle the Mind", Zone::Hand);
    cast(&mut g, blank, None, &[Target::Card(creature)]);
    settle(&mut g);
    let before = g.state.players[p.index()].library.len();
    g.apply_damage_batch(&[DamageEvent {
        source: g.damage_source(creature),
        target: Target::Player(p.other()),
        amount: 1,
        combat: true,
        preventable: true,
    }]);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].library.len(), before);
}
#[test]
fn ecl_transform_sygg_back_protection_prevents_colored_damage_but_not_colorless_or_unpreventable() {
    for p in [Player::P0, Player::P1] {
        let mut g = setup(p);
        sygg_libraries(&mut g);
        let creature = named(&mut g, p, "Hill Giant", Zone::Battlefield);
        let sygg = named(&mut g, p, SYGG_FRONT, Zone::Hand);
        cast(&mut g, sygg, None, &[]);
        sygg_target(&mut g, creature);
        sygg_flip(&mut g, 0, creature);
        assert_eq!(g.state.objects[sygg as usize].card.name(), SYGG_BACK);
        assert_eq!(g.colors(sygg), 1);
        assert!(g.keywords(creature).contains(ALL_COLOR_PROTECTION));
        let red = named(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        let colorless = named(&mut g, p.other(), "Rooftop Percher", Zone::Battlefield);
        let source = g.damage_source(red);
        g.apply_damage_batch(&[DamageEvent {
            source,
            target: Target::Card(creature),
            amount: 2,
            combat: false,
            preventable: true,
        }]);
        while g.advance_replacements(false) {
            let action = g
                .legal_actions()
                .into_iter()
                .find(|a| matches!(a, Action::ChooseReplacement { .. }))
                .unwrap();
            checked(&mut g, action);
        }
        assert_eq!(g.object_view(creature).damage, 0);
        g.apply_damage_batch(&[DamageEvent {
            source,
            target: Target::Card(creature),
            amount: 1,
            combat: false,
            preventable: false,
        }]);
        assert!(!g.advance_replacements(false));
        assert_eq!(g.object_view(creature).damage, 1);
        g.apply_damage_batch(&[DamageEvent {
            source: g.damage_source(colorless),
            target: Target::Card(creature),
            amount: 1,
            combat: false,
            preventable: true,
        }]);
        assert!(!g.advance_replacements(false));
        assert_eq!(g.object_view(creature).damage, 2);
    }
}
#[test]
fn ecl_transform_sygg_protection_until_next_original_turn_rejects_colored_targeting_and_attachments()
 {
    for p in [Player::P0, Player::P1] {
        let mut g = setup(p);
        sygg_libraries(&mut g);
        let creature = named(&mut g, p, "Hill Giant", Zone::Battlefield);
        let aura = named(&mut g, p, "Blossombind", Zone::Hand);
        cast(&mut g, aura, None, &[Target::Card(creature)]);
        settle(&mut g);
        let sygg = named(&mut g, p, SYGG_FRONT, Zone::Hand);
        cast(&mut g, sygg, None, &[]);
        sygg_target(&mut g, creature);
        sygg_flip(&mut g, 0, creature);
        assert_eq!(
            g.object_view(aura).zone,
            Zone::Graveyard,
            "colored Aura removed by protection"
        );
        let shock = named(&mut g, p, "Shock", Zone::Hand);
        checked(&mut g, Action::AnnounceCast { card: shock });
        assert!(!g.legal_actions().contains(&Action::ChooseTarget {
            target: Target::Card(creature)
        }));
        checked(
            &mut g,
            Action::ChooseTarget {
                target: Target::Player(p.other()),
            },
        );
        if g.legal_actions().contains(&Action::FinishTargets) {
            checked(&mut g, Action::FinishTargets);
        }
        let pay = g
            .legal_actions()
            .into_iter()
            .find(|a| matches!(a, Action::PayCosts { .. }))
            .unwrap();
        checked(&mut g, pay);
        settle(&mut g);
        // The original resolving controller owns the duration despite later control changes.
        g.state.objects[sygg as usize].controller = p.other();
        g.state.objects[creature as usize].controller = p.other();
        crate::ecl_scenarios::next_turn(&mut g);
        assert!(g.keywords(creature).contains(ALL_COLOR_PROTECTION));
        crate::ecl_scenarios::next_turn(&mut g);
        assert!(!g.keywords(creature).contains(ALL_COLOR_PROTECTION));
    }
}
#[test]
fn ecl_transform_sygg_back_copy_entry_does_not_grant_protection_and_unblockability_both_faces() {
    for face in [SYGG_FRONT, SYGG_BACK] {
        let p = Player::P0;
        let mut g = setup(p);
        sygg_libraries(&mut g);
        let sygg = named(&mut g, p, face, Zone::Battlefield);
        let blocker = named(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        assert!(!g.keywords(sygg).contains(ALL_COLOR_PROTECTION));
        assert_eq!(g.mana_value(sygg), 2);
        g.state.step = Step::Attackers;
        g.state.pending = Pending::Attackers;
        checked(&mut g, Action::Attack { card: sygg });
        checked(&mut g, Action::FinishAttackers);
        checked(&mut g, Action::Pass);
        checked(&mut g, Action::Pass);
        assert!(!g.legal_actions().contains(&Action::Block {
            blocker,
            attacker: sygg
        }));
    }
}
#[test]
fn ecl_transform_sygg_color_protection_forbids_colored_blocks_but_allows_colorless_combat_damage() {
    for p in [Player::P0, Player::P1] {
        let mut g = setup(p);
        sygg_libraries(&mut g);
        let protected = named(&mut g, p, "Hill Giant", Zone::Battlefield);
        let sygg = named(&mut g, p, SYGG_FRONT, Zone::Hand);
        cast(&mut g, sygg, None, &[]);
        sygg_target(&mut g, protected);
        sygg_flip(&mut g, 0, protected);
        let colored = named(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        let colorless = named(&mut g, p.other(), "Rooftop Percher", Zone::Battlefield);
        g.state.step = Step::Attackers;
        g.state.pending = Pending::Attackers;
        checked(&mut g, Action::Attack { card: protected });
        checked(&mut g, Action::FinishAttackers);
        checked(&mut g, Action::Pass);
        checked(&mut g, Action::Pass);
        assert!(!g.legal_actions().contains(&Action::Block {
            blocker: colored,
            attacker: protected
        }));
        checked(
            &mut g,
            Action::Block {
                blocker: colorless,
                attacker: protected,
            },
        );
        checked(&mut g, Action::FinishBlockers);
        checked(&mut g, Action::Pass);
        checked(&mut g, Action::Pass);
        assert_eq!(g.object_view(protected).zone, Zone::Graveyard);
        assert_eq!(g.object_view(colorless).zone, Zone::Graveyard);
    }
}

const GRUB: &str = "Grub, Storied Matriarch";
fn grub_flip(g: &mut Game, color: usize) {
    g.state.players[g.state.active.index()].mana = [30; 6];
    transform_paid(g, color);
}
fn grub_paid(g: &mut Game, p: Player) -> CardId {
    let id = named(g, p, GRUB, Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 1, 0, 0, 2];
    cast(g, id, None, &[]);
    settle(g);
    assert_eq!(
        g.stats(id),
        Stats {
            power: 2,
            toughness: 1
        }
    );
    assert!(g.keywords(id).contains(Keywords::MENACE));
    grub_flip(g, 3);
    assert_eq!(
        g.state.objects[id as usize].card.name(),
        "Grub, Notorious Auntie"
    );
    id
}
fn grub_attack(g: &mut Game, id: CardId) {
    g.state.objects[id as usize].summoning_sick = false;
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    checked(g, Action::Attack { card: id });
    checked(g, Action::FinishAttackers);
    until_effect(g);
}
fn grub_copies(g: &Game) -> Vec<CardId> {
    g.state
        .objects
        .iter()
        .enumerate()
        .filter(|(_, o)| o.zone == Zone::Battlefield && o.is_token())
        .map(|(i, _)| i as CardId)
        .collect()
}
#[test]
fn ecl_transform_grub_paid_faces_and_optional_goblin_cards_include_kindred() {
    for p in [Player::P0, Player::P1] {
        for return_card in ["Goblin Piker", "Crib Swap"] {
            let mut g = setup(p);
            let card = named(&mut g, p, return_card, Zone::Graveyard);
            let not_goblin = named(&mut g, p, "Bear Cub", Zone::Graveyard);
            let enemy = named(&mut g, p.other(), "Goblin Piker", Zone::Graveyard);
            let id = named(&mut g, p, GRUB, Zone::Hand);
            g.state.players[p.index()].mana = [0, 0, 1, 0, 0, 2];
            cast(&mut g, id, None, &[]);
            g.prepare_triggers();
            for _ in 0..20 {
                if g.legal_actions().contains(&Action::ChooseTarget {
                    target: Target::Card(card),
                }) {
                    break;
                }
                let a = if g.state.pending == Pending::Priority {
                    Action::Pass
                } else {
                    g.legal_actions()
                        .into_iter()
                        .find(|a| matches!(a, Action::PutTrigger { .. }))
                        .unwrap()
                };
                checked(&mut g, a);
            }
            assert!(!g.legal_actions().contains(&Action::ChooseTarget {
                target: Target::Card(not_goblin)
            }));
            assert!(!g.legal_actions().contains(&Action::ChooseTarget {
                target: Target::Card(enemy)
            }));
            checked(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(card),
                },
            );
            settle(&mut g);
            assert_eq!(g.state.objects[card as usize].zone, Zone::Hand);
            let reference = g.object_ref(id);
            grub_flip(&mut g, 3);
            assert_eq!(g.object_ref(id), reference);
            assert_eq!(g.colors(id), 8);
            grub_flip(&mut g, 2);
            assert_eq!(g.colors(id), 4);
            assert_eq!(g.object_ref(id), reference);
        }
    }
}
#[test]
fn ecl_transform_grub_blight_cost_optional_and_copy_does_not_gain_haste() {
    for p in [Player::P0, Player::P1] {
        for pay in [false, true] {
            let mut g = setup(p);
            let grub = grub_paid(&mut g, p);
            let bear = named(&mut g, p, "Bear Cub", Zone::Battlefield);
            let enemy = named(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
            grub_attack(&mut g, grub);
            let before = g.snapshot();
            assert_eq!(
                g.apply(
                    p,
                    Action::Blight {
                        object: g.object_ref(enemy)
                    }
                ),
                Err(Error::IllegalAction)
            );
            assert_eq!(g.snapshot(), before);
            if pay {
                let object = g.object_ref(bear);
                checked(&mut g, Action::Blight { object });
            } else {
                checked(&mut g, Action::DeclineEffectPayment);
            }
            settle(&mut g);
            let tokens = grub_copies(&g);
            assert_eq!(tokens.len(), usize::from(pay));
            assert_eq!(g.object_view(bear).counters.minus_one, u64::from(pay));
            if pay {
                let token = tokens[0];
                assert_eq!(
                    g.stats(token),
                    Stats {
                        power: 2,
                        toughness: 2
                    }
                );
                assert!(g.object_view(token).tapped);
                assert!(g.state.attackers.iter().any(|a| a.card == token));
                assert!(!g.keywords(token).contains(Keywords::HASTE));
                assert!(
                    g.state.delayed_sacrifices.is_none(),
                    "intrinsic ability, not a delayed trigger"
                );
                g.state.active = p.other();
                g.begin_step(Step::End);
                settle(&mut g);
                assert!(
                    !g.on_battlefield(token),
                    "also triggers in opponent end step"
                );
            }
        }
    }
}
#[test]
fn ecl_transform_grub_lethal_blight_copies_before_state_based_actions() {
    for p in [Player::P0, Player::P1] {
        let mut g = setup(p);
        let grub = grub_paid(&mut g, p);
        let victim = named(&mut g, p, "Llanowar Elves", Zone::Battlefield);
        grub_attack(&mut g, grub);
        let object = g.object_ref(victim);
        checked(&mut g, Action::Blight { object });
        settle(&mut g);
        assert_eq!(g.state.objects[victim as usize].zone, Zone::Graveyard);
        let tokens = grub_copies(&g);
        assert_eq!(tokens.len(), 1);
        assert_eq!(
            g.stats(tokens[0]),
            Stats {
                power: 1,
                toughness: 1
            }
        );
        assert_eq!(g.object_view(tokens[0]).counters.minus_one, 0);
    }
}
#[test]
fn ecl_transform_grub_attacking_defender_choice_does_not_create_delayed_sacrifice() {
    for p in [Player::P0, Player::P1] {
        let mut g = setup(p);
        let grub = grub_paid(&mut g, p);
        let bear = named(&mut g, p, "Bear Cub", Zone::Battlefield);
        let walker = named(&mut g, p.other(), "Ajani, Caller of the Pride", Zone::Hand);
        g.move_object(walker, Zone::Battlefield);
        grub_attack(&mut g, grub);
        let object = g.object_ref(bear);
        checked(&mut g, Action::Blight { object });
        assert!(
            matches!(g.state.pending, Pending::EntryAttackingDefender { player } if player == p)
        );
        let defender = CombatDefender::Planeswalker(g.object_ref(walker));
        checked(&mut g, Action::ChooseEntryAttackingDefender { defender });
        settle(&mut g);
        let token = grub_copies(&g)[0];
        assert!(
            g.state
                .attackers
                .iter()
                .any(|a| a.card == token && a.defender == Some(defender))
        );
        assert!(g.state.delayed_sacrifices.is_none());
    }
}
#[test]
fn ecl_transform_grub_copy_intrinsic_sacrifice_is_removed_by_ability_loss() {
    for p in [Player::P0, Player::P1] {
        let mut g = setup(p);
        let grub = grub_paid(&mut g, p);
        let bear = named(&mut g, p, "Bear Cub", Zone::Battlefield);
        grub_attack(&mut g, grub);
        let object = g.object_ref(bear);
        checked(&mut g, Action::Blight { object });
        settle(&mut g);
        let token = grub_copies(&g)[0];
        let aura = named(&mut g, p, "Noggle the Mind", Zone::Hand);
        g.state.players[p.index()].mana = [30; 6];
        g.state.priority = p;
        cast(&mut g, aura, None, &[Target::Card(token)]);
        settle(&mut g);
        g.begin_step(Step::End);
        settle(&mut g);
        assert!(g.on_battlefield(token));
        g.move_object(aura, Zone::Graveyard);
        settle(&mut g);
        g.begin_step(Step::End);
        settle(&mut g);
        assert!(!g.on_battlefield(token));
    }
}
#[test]
fn ecl_transform_grub_attack_packet_survives_source_departure() {
    for p in [Player::P0, Player::P1] {
        let mut g = setup(p);
        let grub = grub_paid(&mut g, p);
        let bear = named(&mut g, p, "Bear Cub", Zone::Battlefield);
        g.state.objects[grub as usize].summoning_sick = false;
        g.state.step = Step::Attackers;
        g.state.pending = Pending::Attackers;
        checked(&mut g, Action::Attack { card: grub });
        checked(&mut g, Action::FinishAttackers);
        g.move_object(grub, Zone::Hand);
        until_effect(&mut g);
        let object = g.object_ref(bear);
        checked(&mut g, Action::Blight { object });
        settle(&mut g);
        assert_eq!(grub_copies(&g).len(), 1);
    }
}
#[test]
fn ecl_transform_grub_self_blight_freezes_simultaneous_lethal_and_legend_choices() {
    for p in [Player::P0, Player::P1] {
        for keep_original in [false, true] {
            let mut g = setup(p);
            let grub = grub_paid(&mut g, p);
            grub_attack(&mut g, grub);
            let original = g.object_ref(grub);
            checked(&mut g, Action::Blight { object: original });
            assert!(matches!(g.state.pending,Pending::Legend{player} if player==p));
            let token = grub_copies(&g)[0];
            assert_eq!(g.stats(grub).toughness, 0);
            assert_eq!(g.stats(token).toughness, 1);
            let object = if keep_original {
                original
            } else {
                g.object_ref(token)
            };
            checked(&mut g, Action::KeepLegend { object });
            settle(&mut g);
            assert_eq!(g.state.objects[grub as usize].zone, Zone::Graveyard);
            assert_eq!(g.on_battlefield(token), !keep_original);
        }
    }
}

const ALL_NONLAND_PERMANENTS: BattlefieldFilter = BattlefieldFilter::NONLAND;
const TRANSFORM_ONE: authored::CardRules = authored::CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
        &[Instruction::TransformTarget, Instruction::gain_life(1)],
    ),
    ..authored::CardRules::EMPTY
};
const TRANSFORM_CHOICE: authored::CardRules = authored::CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::NONE),
        &[
            Instruction::ChoosePermanentToTransform(TransformationFilter {
                permanents: BattlefieldFilter {
                    relation: CastRelation::You,
                    ..ALL_NONLAND_PERMANENTS
                },
                tokens_only: false,
            }),
            Instruction::gain_life(1),
        ],
    ),
    ..authored::CardRules::EMPTY
};
const TRANSFORM_GROUP: authored::CardRules = authored::CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::NONE),
        &[Instruction::TransformPermanents(TransformationFilter {
            permanents: ALL_NONLAND_PERMANENTS,
            tokens_only: false,
        })],
    ),
    ..authored::CardRules::EMPTY
};
const DETECT_GROUP: authored::CardRules = authored::CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::When {
            guard: StepGuard::Expression {
                value: StatValue::CONTROLLER_CREATURES,
                minimum: Some(2),
                maximum: None,
            },
            event: &TriggerCondition::SelfTransforms,
        },
        targets: TargetPlan::Single(TargetSpec::NONE),
        program: &[Instruction::gain_life(1)],
    }],
    ..authored::CardRules::EMPTY
};

#[test]
fn ecl_transform_effect_target_uses_the_exact_legal_incarnation() {
    let p = Player::P0;
    let _fixture = fixture_rules::activate(&[(Card::Divination, &TRANSFORM_ONE)]);
    let mut parent = setup(p);
    let source = named(&mut parent, p, "Divination", Zone::Hand);
    let victim = named(&mut parent, p.other(), FRONT, Zone::Battlefield);
    let object = parent.object_ref(victim);
    parent.add_counter(victim, CounterKind::PlusOne, 1);
    cast(&mut parent, source, None, &[Target::Card(victim)]);

    let mut changed = parent.clone();
    changed.move_object(victim, Zone::Hand);
    changed.move_object(victim, Zone::Battlefield);
    let returned = changed.object_ref(victim);
    assert_ne!(returned, object);
    settle(&mut changed);
    assert_eq!(changed.object_view(victim).reference, returned);
    assert_eq!(changed.object_view(victim).name, FRONT);
    assert_eq!(changed.state.players[p.index()].life, 20);

    let mut flipped_in_response = parent.clone();
    flipped_in_response.transform_permanent(object);
    assert_eq!(flipped_in_response.object_view(victim).name, BACK);
    settle(&mut flipped_in_response);
    assert_eq!(flipped_in_response.object_view(victim).reference, object);
    assert_eq!(flipped_in_response.object_view(victim).name, FRONT);
    assert_eq!(flipped_in_response.state.players[p.index()].life, 21);

    settle(&mut parent);
    assert_eq!(parent.object_view(victim).reference, object);
    assert_eq!(parent.object_view(victim).name, BACK);
    assert_eq!(parent.counter_count(victim, CounterKind::PlusOne), 1);
    assert_eq!(parent.state.players[p.index()].life, 21);

    let mut single_face = setup(p);
    let source = named(&mut single_face, p, "Divination", Zone::Hand);
    let victim = named(&mut single_face, p, "Bear Cub", Zone::Battlefield);
    cast(&mut single_face, source, None, &[Target::Card(victim)]);
    settle(&mut single_face);
    assert_eq!(single_face.object_view(victim).name, "Bear Cub");
    assert_eq!(single_face.state.players[p.index()].life, 21);
}

#[test]
fn ecl_transform_effect_choice_is_mandatory_untargeted_and_resumes_with_no_candidate() {
    let p = Player::P0;
    let _fixture = fixture_rules::activate(&[(Card::Divination, &TRANSFORM_CHOICE)]);
    let mut game = setup(p);
    let source = named(&mut game, p, "Divination", Zone::Hand);
    let controlled = named(&mut game, p, FRONT, Zone::Battlefield);
    let opposing = named(&mut game, p.other(), FRONT, Zone::Battlefield);
    let ordinary = named(&mut game, p, "Bear Cub", Zone::Battlefield);
    let object = game.object_ref(controlled);
    cast(&mut game, source, None, &[]);
    checked(&mut game, Action::Pass);
    checked(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(p));
    assert!(matches!(game.state.pending, Pending::EffectChoice { .. }));
    let legal = game.legal_actions();
    assert!(!legal.contains(&Action::FinishEffectChoice));
    for id in [opposing, ordinary] {
        let choice = Action::ChooseEffectObject {
            object: game.object_ref(id),
        };
        assert!(!legal.contains(&choice));
        let before = game.snapshot();
        assert!(game.apply(p, choice).is_err());
        assert_eq!(game.snapshot(), before);
    }
    checked(&mut game, Action::ChooseEffectObject { object });
    settle(&mut game);
    assert_eq!(game.object_view(controlled).reference, object);
    assert_eq!(game.object_view(controlled).name, BACK);
    assert_eq!(game.object_view(opposing).name, FRONT);
    assert_eq!(game.state.players[p.index()].life, 21);

    game.move_object(controlled, Zone::Graveyard);
    let next = named(&mut game, p, "Divination", Zone::Hand);
    cast(&mut game, next, None, &[]);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 22);
}

#[test]
fn ecl_transform_effect_group_waits_for_each_seat_and_observes_all_resulting_faces() {
    let active = Player::P1;
    let other = active.other();
    let _fixture = fixture_rules::activate(&[
        (Card::Divination, &TRANSFORM_GROUP),
        (Card::from_name(BACK).unwrap(), &DETECT_GROUP),
    ]);
    let mut game = setup(active);
    let source = named(&mut game, active, "Divination", Zone::Hand);
    let active_creature = named(&mut game, active, FRONT, Zone::Battlefield);
    let active_artifact = named(&mut game, active, "Inverted Iceberg", Zone::Battlefield);
    let other_creature = named(&mut game, other, FRONT, Zone::Battlefield);
    let other_artifact = named(&mut game, other, "Inverted Iceberg", Zone::Battlefield);
    let creatures = [active_creature, other_creature].map(|id| game.object_ref(id));
    let artifacts = [active_artifact, other_artifact].map(|id| game.object_ref(id));
    cast(&mut game, source, None, &[]);
    checked(&mut game, Action::Pass);
    checked(&mut game, Action::Pass);

    for (index, player) in [active, other].into_iter().enumerate() {
        assert_eq!(game.actor(), Some(player));
        for (object, name) in creatures.into_iter().map(|object| (object, FRONT)).chain(
            artifacts
                .into_iter()
                .map(|object| (object, "Inverted Iceberg")),
        ) {
            let current = game.object_view(object.card);
            assert_eq!(current.name, name);
            assert_eq!(current.reference, object);
        }
        let choose = Action::ChooseEffectObject {
            object: creatures[index],
        };
        let cross_seat = Action::ChooseEffectObject {
            object: creatures[1 - index],
        };
        assert!(!game.legal_actions().contains(&cross_seat));
        checked(&mut game, choose);
    }
    settle(&mut game);
    for object in creatures {
        let result = game.object_view(object.card);
        assert_eq!(result.name, BACK);
        assert_eq!(result.reference, object);
    }
    for object in artifacts {
        let result = game.object_view(object.card);
        assert_eq!(result.name, "Iceberg Titan");
        assert_eq!(result.reference, object);
    }
    for player in [active, other] {
        assert_eq!(game.state.players[player.index()].life, 21);
    }
}

const OBSERVE_GOLEM_TRANSFORMS: authored::CardRules = authored::CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledPermanentTransforms {
            subtype: Some("Golem"),
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::put_counters(
            Subject::Event,
            CounterKind::PlusOne,
            1,
        )],
    }],
    ..authored::CardRules::EMPTY
};
const ADD_GOLEM_TYPE: authored::CardRules = authored::CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
        &[Instruction::AddCreatureTypes {
            subject: Subject::Targets,
            types: &["Golem"],
        }],
    ),
    ..authored::CardRules::EMPTY
};
const OBSERVE_TRANSFORMS_DRAW: authored::CardRules = authored::CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledPermanentTransforms { subtype: None },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::IfOptionalAbilityUnused { skip: 3 },
            Instruction::may(2),
            Instruction::RecordOncePerTurn,
            Instruction::draw(1),
        ],
    }],
    ..authored::CardRules::EMPTY
};

#[test]
fn ecl_transform_observer_checks_resulting_subtype_controller_and_incarnation() {
    let player = Player::P0;
    let _fixture = fixture_rules::activate(&[
        (
            Card::from_name("Bear Cub").unwrap(),
            &OBSERVE_GOLEM_TRANSFORMS,
        ),
        (Card::Divination, &ADD_GOLEM_TYPE),
    ]);
    let mut game = setup(player);
    named(&mut game, player, "Bear Cub", Zone::Battlefield);
    let enters_back = named(&mut game, player, "Inverted Iceberg", Zone::Exile);
    let entry = game
        .source_return_entry(game.object_ref(enters_back), Zone::Exile, true, None)
        .unwrap();
    game.stage_entries(vec![entry], None);
    assert!(game.object_view(enters_back).has_subtype("Golem"));
    assert!(game.state.pending_triggers.is_empty());

    let printed = named(&mut game, player, "Inverted Iceberg", Zone::Battlefield);
    let granted = named(&mut game, player, FRONT, Zone::Battlefield);
    let nonmatching = named(&mut game, player, "Tithing Blade", Zone::Battlefield);
    let opposing = named(
        &mut game,
        player.other(),
        "Inverted Iceberg",
        Zone::Battlefield,
    );
    let spell = named(&mut game, player, "Divination", Zone::Hand);
    cast(&mut game, spell, None, &[Target::Card(granted)]);
    settle(&mut game);
    assert!(game.object_view(granted).has_subtype("Golem"));
    assert!(!game.object_view(printed).has_subtype("Golem"));

    let objects = [printed, granted, nonmatching, opposing].map(|id| game.object_ref(id));
    game.transform_permanents(&objects);
    let recipients: Vec<_> = game
        .state
        .pending_triggers
        .iter()
        .map(|item| item.event_object.as_ref().unwrap().object)
        .collect();
    assert_eq!(recipients.as_slice(), &objects[..2]);

    let mut returned = game.clone();
    returned.move_object(printed, Zone::Hand);
    returned.move_object(printed, Zone::Battlefield);
    assert_ne!(returned.object_ref(printed), objects[0]);
    settle(&mut returned);
    assert_eq!(returned.counter_count(printed, CounterKind::PlusOne), 0);
    assert_eq!(returned.counter_count(granted, CounterKind::PlusOne), 1);

    settle(&mut game);
    for card in [printed, granted] {
        assert_eq!(game.counter_count(card, CounterKind::PlusOne), 1);
    }
    for card in [enters_back, nonmatching, opposing] {
        assert_eq!(game.counter_count(card, CounterKind::PlusOne), 0);
    }
}

#[test]
fn ecl_transform_observer_limits_optional_draw_only_after_acceptance() {
    let player = Player::P1;
    let _fixture = fixture_rules::activate(&[(
        Card::from_name("Bear Cub").unwrap(),
        &OBSERVE_TRANSFORMS_DRAW,
    )]);
    let mut game = setup(player);
    named(&mut game, player, "Bear Cub", Zone::Battlefield);
    let objects = ["Inverted Iceberg", "Tithing Blade", FRONT]
        .map(|name| named(&mut game, player, name, Zone::Battlefield))
        .map(|id| game.object_ref(id));

    let mut prohibited = game.clone();
    let prohibition = named(&mut prohibited, player, "Mornsong Aria", Zone::Battlefield);
    prohibited.transform_permanent(objects[0]);
    prohibited.prepare_triggers();
    checked(&mut prohibited, Action::Pass);
    checked(&mut prohibited, Action::Pass);
    assert_eq!(prohibited.state.pending, Pending::Priority);
    assert!(prohibited.state.stack.is_empty());
    assert_eq!(prohibited.hand_count(player), 0);
    prohibited.move_object(prohibition, Zone::Exile);
    prohibited.transform_permanent(objects[0]);
    assert_eq!(prohibited.state.pending_triggers.len(), 1);

    game.transform_permanents(&objects);
    assert_eq!(game.state.pending_triggers.len(), objects.len());
    game.prepare_triggers();

    let mut offers = 0;
    for _ in 0..30 {
        if game.state.pending == Pending::Priority && game.state.stack.is_empty() {
            break;
        }
        let action = if matches!(game.state.pending, Pending::EffectOptional { .. }) {
            offers += 1;
            Action::ChooseOptional {
                accept: offers == 2,
            }
        } else {
            game.legal_actions()
                .into_iter()
                .find(|action| matches!(action, Action::Pass | Action::PutTrigger { .. }))
                .unwrap()
        };
        checked(&mut game, action);
    }
    assert_eq!(offers, 2);
    assert!(game.state.stack.is_empty());
    assert_eq!(game.hand_count(player), 1);

    game.transform_permanent(objects[0]);
    assert!(game.state.pending_triggers.is_empty());
}

const TRANSFORM_ATTEMPT: authored::CardRules = authored::CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChoosePermanentToAttemptTransform(TransformationFilter {
                permanents: BattlefieldFilter {
                    relation: CastRelation::You,
                    subtype: Some("Incubator"),
                    ..ALL_NONLAND_PERMANENTS
                },
                tokens_only: true,
            }),
            Instruction::gain_life(1),
        ],
    ),
    ..authored::CardRules::EMPTY
};

#[test]
fn ecl_transform_attempt_offers_a_single_faced_incubator_token() {
    let player = Player::P0;
    let _fixture = fixture_rules::activate(&[
        (Card::Divination, &CREATE_INCUBATORS),
        (Card::from_name("Opt").unwrap(), &COPY_INCUBATOR_TEST),
        (Card::from_name("Shock").unwrap(), &TRANSFORM_ATTEMPT),
    ]);
    let mut game = setup(player);
    let creation = named(&mut game, player, "Divination", Zone::Hand);
    cast(&mut game, creation, None, &[]);
    settle(&mut game);
    let original = game
        .state
        .objects
        .iter()
        .enumerate()
        .find_map(|(id, object)| (object.card == INCUBATOR).then(|| game.object_ref(id as CardId)))
        .unwrap();
    let clone = named(&mut game, player, "Waxen Shapethief", Zone::Hand);
    cast(&mut game, clone, None, &[]);
    checked(&mut game, Action::Pass);
    checked(&mut game, Action::Pass);
    checked(
        &mut game,
        Action::ChooseEntryCopy {
            object: Some(original),
        },
    );
    settle(&mut game);
    assert!(game.object_view(clone).has_subtype("Incubator"));
    assert!(game.object_view(clone).face.is_none());

    let copy = named(&mut game, player, "Opt", Zone::Hand);
    let token = game.state.objects.len() as CardId;
    cast(&mut game, copy, None, &[Target::Card(clone)]);
    settle(&mut game);
    let token = game.object_view(token);
    assert!(token.is_token() && token.has_subtype("Incubator"));
    assert!(token.face.is_none());

    let spell = named(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, spell, None, &[]);
    checked(&mut game, Action::Pass);
    checked(&mut game, Action::Pass);
    let action = Action::ChooseEffectObject {
        object: token.reference,
    };
    let legal = game.legal_actions();
    assert!(legal.contains(&action));
    assert!(!legal.contains(&Action::ChooseEffectObject {
        object: game.object_ref(clone),
    }));

    let mut live = game.clone();
    checked(&mut live, Action::ChooseEffectObject { object: original });
    settle(&mut live);
    assert!(live.object_view(original.card).has_subtype("Phyrexian"));
    assert_eq!(live.state.players[player.index()].life, 21);

    checked(&mut game, action);
    settle(&mut game);
    assert_eq!(
        game.object_view(token.reference.card).reference,
        token.reference
    );
    assert!(
        game.object_view(token.reference.card)
            .has_subtype("Incubator")
    );
    assert!(game.object_view(original.card).has_subtype("Incubator"));
    assert_eq!(game.state.players[player.index()].life, 21);
}

const TRANSFORM_RESTRICTING_AURA: authored::CardRules = authored::CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE))),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::EnchantedCreatureCannotTransform],
    }],
    ..authored::CardRules::EMPTY
};

#[test]
fn transform_prohibition_uses_the_live_exact_enchanted_creature() {
    let player = Player::P0;
    let _fixture = fixture_rules::activate(&[
        (Card::Divination, &TRANSFORM_CHOICE),
        (
            Card::from_name("Pacifism").unwrap(),
            &TRANSFORM_RESTRICTING_AURA,
        ),
    ]);
    let mut game = setup(player);
    let bound = named(&mut game, player, FRONT, Zone::Battlefield);
    let free = named(
        &mut game,
        player,
        "Ayara, Widow of the Realm",
        Zone::Battlefield,
    );
    let aura = named(&mut game, player, "Pacifism", Zone::Hand);
    cast(&mut game, aura, None, &[Target::Card(bound)]);
    settle(&mut game);
    let bound = game.object_ref(bound);
    let free = game.object_ref(free);
    assert_eq!(game.object_view(aura).attached_to, Some(bound));

    let spell = named(&mut game, player, "Divination", Zone::Hand);
    cast(&mut game, spell, None, &[]);
    checked(&mut game, Action::Pass);
    checked(&mut game, Action::Pass);
    let illegal = Action::ChooseEffectObject { object: bound };
    let legal = Action::ChooseEffectObject { object: free };
    assert!(!game.legal_actions().contains(&illegal));
    let before = game.snapshot();
    assert!(game.apply(player, illegal).is_err());
    assert_eq!(game.snapshot(), before);
    checked(&mut game, legal);
    settle(&mut game);
    assert_eq!(game.object_view(bound.card).name, FRONT);
    assert_eq!(game.object_view(free.card).name, "Ayara, Furnace Queen");

    game.move_object(aura, Zone::Graveyard);
    game.transform_permanent(bound);
    assert_eq!(game.object_view(bound.card).reference, bound);
    assert_eq!(game.object_view(bound.card).name, BACK);
}

#[test]
fn transform_choice_indexes_attachments_once_as_the_board_grows() {
    let player = Player::P0;
    let _fixture = fixture_rules::activate(&[
        (Card::Divination, &TRANSFORM_CHOICE),
        (
            Card::from_name("Pacifism").unwrap(),
            &TRANSFORM_RESTRICTING_AURA,
        ),
    ]);
    for width in [40, 171] {
        let mut game = setup(player);
        let mut expected = vec![Action::Concede];
        for index in 0..width {
            let id = named(&mut game, player, "Kessig Prowler", Zone::Battlefield);
            let object = game.object_ref(id);
            if index % 2 == 0 {
                let aura = named(&mut game, player, "Pacifism", Zone::Battlefield);
                game.state.objects[aura as usize].attached_to = Some(object);
            } else {
                expected.push(Action::ChooseEffectObject { object });
            }
        }
        let spell = named(&mut game, player, "Divination", Zone::Hand);
        cast(&mut game, spell, None, &[]);
        for _ in 0..2 {
            let actor = game.actor().unwrap();
            game.apply(actor, Action::Pass).unwrap();
        }
        assert!(matches!(game.state.pending, Pending::EffectChoice { .. }));

        Game::limit_next_legality_check(96 * game.state.objects.len());
        assert_eq!(game.legal_actions(), expected, "board width {width}");
    }
}

const BLANK_TRANSFORM_AURA: authored::CardRules = authored::CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::ENCHANTMENT)),
        &[Instruction::RemoveTargetAbilitiesUntilEndOfTurn],
    ),
    ..authored::CardRules::EMPTY
};
const MAKE_NIGHT: authored::CardRules = authored::CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::BecomeDayNight(DayNight::Night)],
    ),
    ..authored::CardRules::EMPTY
};

#[test]
fn transform_prohibition_applies_to_target_batch_and_daybound_until_the_aura_is_blank() {
    let player = Player::P0;
    let _fixture = fixture_rules::activate(&[
        (Card::Divination, &TRANSFORM_GROUP),
        (Card::from_name("Unsummon").unwrap(), &TRANSFORM_ONE),
        (
            Card::from_name("Disenchant").unwrap(),
            &BLANK_TRANSFORM_AURA,
        ),
        (Card::from_name("Opt").unwrap(), &MAKE_NIGHT),
        (
            Card::from_name("Pacifism").unwrap(),
            &TRANSFORM_RESTRICTING_AURA,
        ),
    ]);
    let mut game = setup(player);
    let bound = named(&mut game, player, FRONT, Zone::Battlefield);
    let free = named(
        &mut game,
        player,
        "Ayara, Widow of the Realm",
        Zone::Battlefield,
    );
    let aura = named(&mut game, player, "Pacifism", Zone::Hand);
    cast(&mut game, aura, None, &[Target::Card(bound)]);
    settle(&mut game);
    let target = named(&mut game, player, "Unsummon", Zone::Hand);
    cast(&mut game, target, None, &[Target::Card(bound)]);
    settle(&mut game);
    assert_eq!(game.object_view(bound).name, FRONT);
    assert_eq!(game.state.players[player.index()].life, 21);
    let all = named(&mut game, player, "Divination", Zone::Hand);
    cast(&mut game, all, None, &[]);
    settle(&mut game);
    assert_eq!(game.object_view(free).name, "Ayara, Furnace Queen");
    assert_eq!(game.object_view(bound).name, FRONT);

    let daybound = named(&mut game, player, "Reckless Stormseeker", Zone::Hand);
    cast(&mut game, daybound, None, &[]);
    settle(&mut game);
    assert_eq!(game.observe(player).day_night, Some(DayNight::Day));
    let daybound_aura = named(&mut game, player, "Pacifism", Zone::Hand);
    cast(&mut game, daybound_aura, None, &[Target::Card(daybound)]);
    settle(&mut game);
    let night = named(&mut game, player, "Opt", Zone::Hand);
    cast(&mut game, night, None, &[]);
    settle(&mut game);
    assert_eq!(game.observe(player).day_night, Some(DayNight::Night));
    assert_eq!(game.object_view(daybound).name, "Reckless Stormseeker");
    assert_eq!(game.transform_serial(game.object_ref(daybound)), 0);

    let night_entry = named(&mut game, player, "Reckless Stormseeker", Zone::Hand);
    cast(&mut game, night_entry, None, &[]);
    settle(&mut game);
    assert_eq!(game.object_view(night_entry).name, "Storm-Charged Slasher");
    assert_eq!(game.transform_serial(game.object_ref(night_entry)), 0);

    let blank = named(&mut game, player, "Disenchant", Zone::Hand);
    cast(&mut game, blank, None, &[Target::Card(daybound_aura)]);
    settle(&mut game);
    assert_eq!(game.object_view(daybound).name, "Storm-Charged Slasher");
    assert_eq!(game.transform_serial(game.object_ref(daybound)), 1);
    // Blanking also removes the enchant ability. The now-illegal Aura goes
    // to its owner's graveyard as a state-based action (CR 704.5m).
    assert_eq!(game.object_view(daybound_aura).zone, Zone::Graveyard);
    assert_eq!(game.object_view(daybound_aura).attached_to, None);
}

const OBSERVE_NONHUMAN_TRANSFORMS: authored::CardRules = authored::CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledNonHumanCreatureTransforms,
        &[Instruction::gain_life(1)],
    )],
    ..authored::CardRules::EMPTY
};
#[test]
fn transform_subtype_observer_near_misses_scale_with_distinct_conditions() {
    let player = Player::P0;
    let _fixture = fixture_rules::activate(&[(
        Card::from_name("Bear Cub").unwrap(),
        &OBSERVE_GOLEM_TRANSFORMS,
    )]);
    const TRANSFORMS: usize = 40;
    for observers in [1, 32] {
        let mut game = setup(player);
        for _ in 0..observers {
            named(&mut game, player, "Bear Cub", Zone::Battlefield);
        }
        let objects: Vec<_> = (0..TRANSFORMS)
            .map(|_| {
                let id = named(&mut game, player, "Kessig Prowler", Zone::Battlefield);
                game.object_ref(id)
            })
            .collect();

        faces::take_transform_subtype_checks();
        game.transform_permanents(&objects);
        assert!(objects.iter().all(|object| {
            let view = game.object_view(object.card);
            view.name == "Sinuous Predator" && !view.has_subtype("Golem")
        }));
        assert!(game.state.pending_triggers.is_empty());
        assert_eq!(
            faces::take_transform_subtype_checks(),
            TRANSFORMS,
            "{observers} observers"
        );
    }
}

#[test]
fn transform_subtype_observers_keep_source_and_ability_order_for_each_result() {
    const fn observe(condition: TriggerCondition) -> TriggeredAbility {
        const EFFECT: &[Instruction] = &[Instruction::gain_life(1)];
        TriggeredAbility::untargeted(condition, EFFECT)
    }
    const fn subtype(subtype: &'static str) -> TriggeredAbility {
        observe(TriggerCondition::ControlledPermanentTransforms {
            subtype: Some(subtype),
        })
    }
    const NONHUMAN: TriggeredAbility =
        observe(TriggerCondition::ControlledNonHumanCreatureTransforms);
    const FIRST: authored::CardRules = authored::CardRules {
        effect: Effect::Creature(2, 2),
        triggers: &[
            subtype("Golem"),
            subtype("Werewolf"),
            observe(TriggerCondition::ControlledPermanentTransforms { subtype: None }),
            subtype("Eldrazi"),
            NONHUMAN,
        ],
        ..authored::CardRules::EMPTY
    };
    const SECOND: authored::CardRules = authored::CardRules {
        effect: Effect::Creature(2, 2),
        triggers: &[
            subtype("Eldrazi"),
            NONHUMAN,
            subtype("Werewolf"),
            observe(TriggerCondition::ControlledPermanentTransformsOrEntersTransformed),
        ],
        ..authored::CardRules::EMPTY
    };
    let player = Player::P0;
    let _fixture = fixture_rules::activate(&[
        (Card::from_name("Bear Cub").unwrap(), &FIRST),
        (Card::GrizzlyBears, &SECOND),
    ]);
    let mut game = setup(player);
    let first = named(&mut game, player, "Bear Cub", Zone::Battlefield);
    let second = named(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let prowler = named(&mut game, player, "Kessig Prowler", Zone::Battlefield);
    let iceberg = named(&mut game, player, "Inverted Iceberg", Zone::Battlefield);
    let [prowler, iceberg] = [prowler, iceberg].map(|id| game.object_ref(id));
    game.transform_permanents(&[prowler, iceberg]);
    let emitted: Vec<_> = game
        .state
        .pending_triggers
        .iter()
        .map(|trigger| {
            let StackKind::TriggeredAbility { ability } = trigger.kind else {
                panic!("unexpected transform event packet");
            };
            (
                trigger.event_object.as_ref().unwrap().object,
                trigger.source.unwrap().id,
                ability,
            )
        })
        .collect();
    assert_eq!(
        emitted,
        [
            (prowler, first, 1),
            (prowler, first, 2),
            (prowler, first, 3),
            (prowler, second, 0),
            (prowler, second, 2),
            (prowler, second, 3),
            (prowler, first, 4),
            (prowler, second, 1),
            (iceberg, first, 0),
            (iceberg, first, 2),
            (iceberg, second, 3),
            (iceberg, first, 4),
            (iceberg, second, 1),
        ]
    );
}

const OBSERVE_EQUIPPED_TRANSFORMS: authored::CardRules = authored::CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::EquippedCreatureTransforms,
        &[Instruction::gain_life(1)],
    )],
    ..authored::CardRules::EMPTY
};
const ADD_HUMAN_TYPE: authored::CardRules = authored::CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
        &[Instruction::AddCreatureTypes {
            subject: Subject::Targets,
            types: &["Human"],
        }],
    ),
    ..authored::CardRules::EMPTY
};

#[test]
fn transform_observer_uses_resulting_creature_types_and_excludes_transformed_entry() {
    let player = Player::P0;
    let _fixture = fixture_rules::activate(&[
        (
            Card::from_name("Bear Cub").unwrap(),
            &OBSERVE_NONHUMAN_TRANSFORMS,
        ),
        (Card::from_name("Opt").unwrap(), &ADD_HUMAN_TYPE),
        (Card::Divination, &TRANSFORM_GROUP),
    ]);
    let mut game = setup(player);
    named(&mut game, player, "Bear Cub", Zone::Battlefield);
    let entering = named(&mut game, player, "Inverted Iceberg", Zone::Exile);
    let entry = game
        .source_return_entry(game.object_ref(entering), Zone::Exile, true, None)
        .unwrap();
    game.stage_entries(vec![entry], None);
    assert_eq!(game.object_view(entering).name, "Iceberg Titan");
    assert!(game.state.pending_triggers.is_empty());
    let qualifies = named(&mut game, player, "Inverted Iceberg", Zone::Battlefield);
    let remains_noncreature = named(&mut game, player, "Tithing Blade", Zone::Battlefield);
    let human = named(&mut game, player, FRONT, Zone::Battlefield);
    let opposing = named(
        &mut game,
        player.other(),
        "Inverted Iceberg",
        Zone::Battlefield,
    );
    let spell = named(&mut game, player, "Opt", Zone::Hand);
    cast(&mut game, spell, None, &[Target::Card(human)]);
    settle(&mut game);

    let mass = named(&mut game, player, "Divination", Zone::Hand);
    cast(&mut game, mass, None, &[]);
    settle(&mut game);
    assert_eq!(game.object_view(qualifies).name, "Iceberg Titan");
    assert_eq!(game.object_view(entering).name, "Inverted Iceberg");
    assert_eq!(game.object_view(opposing).name, "Iceberg Titan");
    assert!(!game.object_view(remains_noncreature).is_creature());
    assert_eq!(game.object_view(human).name, BACK);
    assert!(game.object_view(human).has_subtype("Human"));
    assert_eq!(game.state.players[player.index()].life, 21);
    assert_eq!(game.state.players[player.other().index()].life, 20);
}

#[test]
fn equipped_transform_observer_keeps_its_event_after_the_bearer_stops_being_a_creature() {
    let player = Player::P0;
    let _fixture = fixture_rules::activate(&[
        (
            Card::from_name("Short Sword").unwrap(),
            &OBSERVE_EQUIPPED_TRANSFORMS,
        ),
        (Card::Divination, &TRANSFORM_GROUP),
    ]);
    let mut game = setup(player);
    let bearer = named(&mut game, player, "Inverted Iceberg", Zone::Exile);
    let entry = game
        .source_return_entry(game.object_ref(bearer), Zone::Exile, true, None)
        .unwrap();
    game.stage_entries(vec![entry], None);
    let sword = named(&mut game, player.other(), "Short Sword", Zone::Battlefield);
    let sword_ref = game.object_ref(sword);
    let bearer_ref = game.object_ref(bearer);
    assert!(game.attach_equipment(sword_ref, bearer_ref));
    let other = named(&mut game, player, FRONT, Zone::Battlefield);
    let unconnected = named(&mut game, player.other(), "Short Sword", Zone::Battlefield);
    assert!(game.object_view(unconnected).attached_to.is_none());

    let mass = named(&mut game, player, "Divination", Zone::Hand);
    cast(&mut game, mass, None, &[]);
    settle(&mut game);
    assert_eq!(game.object_view(bearer).name, "Inverted Iceberg");
    assert_eq!(game.object_view(bearer).reference, bearer_ref);
    assert_eq!(game.object_view(other).name, BACK);
    assert_eq!(game.object_view(sword).attached_to, None);
    assert_eq!(game.state.players[player.index()].life, 20);
    assert_eq!(game.state.players[player.other().index()].life, 21);
}

const TRANSFORM_ENTERING_WEREWOLF: authored::CardRules = authored::CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::enters_you(EntryPredicate::Permanent {
            kinds: CREATURE_KIND,
            subtypes: &["Werewolf"],
            tokens: None,
        }),
        &[
            Instruction::may_if(OptionalCondition::TransformableEnteringPermanent, 1),
            Instruction::TransformEnteringPermanent,
        ],
    )],
    ..authored::CardRules::EMPTY
};

#[test]
fn transform_untargeted_entrant_follows_exact_object_and_ignores_other_objects_serial() {
    let player = Player::P0;
    let _fixture = fixture_rules::activate(&[
        (
            Card::from_name("Bear Cub").unwrap(),
            &TRANSFORM_ENTERING_WEREWOLF,
        ),
        (Card::from_name("Opt").unwrap(), &TRANSFORM_ONE),
    ]);
    let mut game = setup(player);
    let observer = named(&mut game, player, "Bear Cub", Zone::Battlefield);
    let entrant = named(&mut game, player, "Kessig Prowler", Zone::Hand);
    cast(&mut game, entrant, None, &[]);
    checked(&mut game, Action::Pass);
    checked(&mut game, Action::Pass);
    let entered = game.object_ref(entrant);
    assert_eq!(game.state.stack.len(), 1);
    let packet = game.state.stack.last().unwrap();
    assert!(packet.targets.is_empty());
    assert_eq!(packet.entering_object, Some(entered));

    let mut leaves = game.clone();
    leaves.move_object(observer, Zone::Graveyard);
    leaves.move_object(entrant, Zone::Hand);
    leaves.move_object(entrant, Zone::Battlefield);
    let returned = leaves.object_ref(entrant);
    assert_ne!(returned, entered);
    assert_eq!(leaves.state.stack[0].entering_object, Some(entered));
    checked(&mut leaves, Action::Pass);
    checked(&mut leaves, Action::Pass);
    assert_eq!(leaves.state.pending, Pending::Priority);
    assert!(leaves.state.stack.is_empty());
    assert_eq!(leaves.transform_serial(returned), 0);

    let mut response = game.clone();
    let spell = named(&mut response, player, "Opt", Zone::Hand);
    cast(&mut response, spell, None, &[Target::Card(entrant)]);
    checked(&mut response, Action::Pass);
    checked(&mut response, Action::Pass);
    assert_eq!(response.object_view(entrant).name, "Sinuous Predator");
    assert_eq!(response.transform_serial(entered), 1);
    checked(&mut response, Action::Pass);
    checked(&mut response, Action::Pass);
    checked(&mut response, Action::ChooseOptional { accept: true });
    assert_eq!(response.object_view(entrant).name, "Kessig Prowler");
    assert_eq!(response.transform_serial(entered), 2);

    game.move_object(observer, Zone::Graveyard);
    checked(&mut game, Action::Pass);
    checked(&mut game, Action::Pass);
    let mut declined = game.clone();
    checked(&mut declined, Action::ChooseOptional { accept: false });
    assert_eq!(declined.object_view(entrant).name, "Kessig Prowler");
    checked(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.object_view(entrant).name, "Sinuous Predator");
    assert_eq!(game.object_view(entrant).reference, entered);
}

#[test]
fn transform_self_entrant_honors_the_source_transform_serial() {
    let player = Player::P0;
    let _fixture = fixture_rules::activate(&[
        (
            Card::from_name("Sinuous Predator").unwrap(),
            &TRANSFORM_ENTERING_WEREWOLF,
        ),
        (Card::from_name("Opt").unwrap(), &TRANSFORM_ONE),
    ]);
    let mut game = setup(player);
    let entering = named(&mut game, player, "Kessig Prowler", Zone::Exile);
    let entry = game
        .source_return_entry(game.object_ref(entering), Zone::Exile, true, None)
        .unwrap();
    game.stage_entries(vec![entry], None);
    let exact = game.object_ref(entering);
    game.prepare_triggers();
    let mut unchanged = game.clone();
    checked(&mut unchanged, Action::Pass);
    checked(&mut unchanged, Action::Pass);
    checked(&mut unchanged, Action::ChooseOptional { accept: true });
    assert_eq!(unchanged.object_view(entering).name, "Kessig Prowler");
    assert_eq!(unchanged.transform_serial(exact), 1);

    let spell = named(&mut game, player, "Opt", Zone::Hand);
    cast(&mut game, spell, None, &[Target::Card(entering)]);
    settle(&mut game);
    assert_eq!(game.object_view(entering).name, "Kessig Prowler");
    assert_eq!(game.transform_serial(exact), 1);
}

const DELAY_TRANSFORM_ON_NON_ANGEL_DEATH: authored::CardRules = authored::CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[
        TriggeredAbility::on_departure(
            DepartureRule {
                excluded_subtype: Some("Angel"),
                ..DepartureRule::YOUR_CREATURE_DIES
            },
            &[Instruction::ScheduleStep {
                step: TriggerStep::Upkeep,
                relation: CastRelation::Any,
                ability: 1,
                this_turn_only: false,
            }],
        ),
        TriggeredAbility::untargeted(TriggerCondition::Reflexive, &[Instruction::TransformSource]),
    ],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::IntrinsicCreatureSubtypes(&["Angel"])],
    }],
    extras: &authored::CardExtras::TRANSFORMING,
    ..authored::CardRules::EMPTY
};
const ADD_ANGEL_TYPE: authored::CardRules = authored::CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
        &[Instruction::AddCreatureTypes {
            subject: Subject::Targets,
            types: &["Angel"],
        }],
    ),
    ..authored::CardRules::EMPTY
};
const END_TURN_FOR_DELAYED_TRANSFORM: authored::CardRules = authored::CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::EndTurn]),
    ..authored::CardRules::EMPTY
};

#[test]
fn delayed_transform_uses_predeath_subtype_and_the_next_actual_upkeep_once() {
    let player = Player::P0;
    let _fixture = fixture_rules::activate(&[
        (
            Card::from_name(FRONT).unwrap(),
            &DELAY_TRANSFORM_ON_NON_ANGEL_DEATH,
        ),
        (Card::from_name("Opt").unwrap(), &ADD_ANGEL_TYPE),
        (
            Card::from_name("Unsummon").unwrap(),
            &END_TURN_FOR_DELAYED_TRANSFORM,
        ),
    ]);
    let mut game = setup(player);
    let observer = named(&mut game, player, FRONT, Zone::Battlefield);
    let angel = named(&mut game, player, "Bear Cub", Zone::Battlefield);
    let non_angels =
        ["Grizzly Bears", "Bear Cub"].map(|name| named(&mut game, player, name, Zone::Battlefield));
    let opponent = named(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let grant = named(&mut game, player, "Opt", Zone::Hand);
    cast(&mut game, grant, None, &[Target::Card(angel)]);
    settle(&mut game);
    assert!(game.object_view(angel).has_subtype("Angel"));

    for (victim, expected_delays) in [
        (angel, 0),
        (opponent, 0),
        (non_angels[0], 1),
        (non_angels[1], 2),
    ] {
        let murder = named(&mut game, player, "Murder", Zone::Hand);
        cast(&mut game, murder, None, &[Target::Card(victim)]);
        settle(&mut game);
        assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
        assert_eq!(game.object_view(observer).name, FRONT);
        assert_eq!(
            game.observe(player)
                .delayed_steps
                .as_ref()
                .map_or(0, Vec::len),
            expected_delays
        );
    }
    let observer = game.object_ref(observer);
    for skip_next_turn in [false, true] {
        let mut branch = game.clone();
        if skip_next_turn {
            branch.state.turn_skips.get_or_insert_default()[player.other().index()] = 1;
        }
        let end = named(&mut branch, player, "Unsummon", Zone::Hand);
        cast(&mut branch, end, None, &[]);
        settle(&mut branch);
        assert_eq!(branch.state.step, Step::Upkeep);
        assert_eq!(
            branch.state.active,
            if skip_next_turn {
                player
            } else {
                player.other()
            }
        );
        assert!(branch.observe(player).delayed_steps.is_none());
        assert_eq!(branch.object_view(observer.card).name, BACK);
        assert_eq!(branch.object_view(observer.card).reference, observer);
        assert_eq!(branch.transform_serial(observer), 1);
    }
}

#[test]
fn delayed_transform_captures_departed_source_and_ignores_reentry_or_intervening_transform() {
    let player = Player::P1;
    let _fixture = fixture_rules::activate(&[
        (
            Card::from_name(FRONT).unwrap(),
            &DELAY_TRANSFORM_ON_NON_ANGEL_DEATH,
        ),
        (Card::from_name("Opt").unwrap(), &TRANSFORM_ONE),
        (
            Card::from_name("Unsummon").unwrap(),
            &END_TURN_FOR_DELAYED_TRANSFORM,
        ),
    ]);
    let mut game = setup(player);
    let observer = named(&mut game, player, FRONT, Zone::Battlefield);
    let original = game.object_ref(observer);
    let non_angel = named(&mut game, player, "Bear Cub", Zone::Battlefield);

    let mut departed = game.clone();
    let wipe = named(&mut departed, player, "Day of Judgment", Zone::Hand);
    cast(&mut departed, wipe, None, &[]);
    settle(&mut departed);
    assert_eq!(departed.object_view(observer).zone, Zone::Graveyard);
    let receipts = departed.observe(player).delayed_steps.unwrap();
    assert_eq!(receipts.len(), 1);
    assert_eq!(receipts[0].item.source.unwrap().object, original);
    departed.move_object(observer, Zone::Battlefield);
    let returned = departed.object_ref(observer);
    assert_ne!(returned, original);
    let end = named(&mut departed, player, "Unsummon", Zone::Hand);
    cast(&mut departed, end, None, &[]);
    settle(&mut departed);
    assert_eq!(departed.state.step, Step::Upkeep);
    assert_eq!(departed.object_view(observer).name, FRONT);
    assert_eq!(departed.transform_serial(returned), 0);
    assert!(departed.observe(player).delayed_steps.is_none());

    let kill = named(&mut game, player, "Murder", Zone::Hand);
    cast(&mut game, kill, None, &[Target::Card(non_angel)]);
    settle(&mut game);
    let flip = named(&mut game, player, "Opt", Zone::Hand);
    cast(&mut game, flip, None, &[Target::Card(observer)]);
    settle(&mut game);
    assert_eq!(game.object_view(observer).name, BACK);
    let end = named(&mut game, player, "Unsummon", Zone::Hand);
    cast(&mut game, end, None, &[]);
    settle(&mut game);
    assert_eq!(game.state.step, Step::Upkeep);
    assert_eq!(game.object_view(observer).name, BACK);
    assert_eq!(game.transform_serial(original), 1);
}

const TRANSFORM_IF_EQUIPPED: authored::CardRules = authored::CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::SourceEquippedOnBattlefield,
            event: &TriggerCondition::YOUR_END_STEP,
        },
        &[Instruction::TransformSource],
    )],
    extras: &authored::CardExtras::TRANSFORMING,
    ..authored::CardRules::EMPTY
};

#[test]
fn transform_if_equipped_rechecks_actual_equipment_at_the_end_step_and_resolution() {
    let player = Player::P0;
    let _fixture =
        fixture_rules::activate(&[(Card::from_name(FRONT).unwrap(), &TRANSFORM_IF_EQUIPPED)]);
    let mut game = setup(player);
    let creature = named(&mut game, player, FRONT, Zone::Battlefield);
    let enchantment = named(&mut game, player, "Pacifism", Zone::Hand);
    cast(&mut game, enchantment, None, &[Target::Card(creature)]);
    settle(&mut game);
    game.state.step = Step::Main2;

    let mut enchanted_only = game.clone();
    checked(&mut enchanted_only, Action::Pass);
    checked(&mut enchanted_only, Action::Pass);
    assert_eq!(enchanted_only.state.step, Step::End);
    assert!(enchanted_only.state.stack.is_empty());
    assert_eq!(enchanted_only.object_view(creature).name, FRONT);

    let equipment = named(&mut game, player, "Short Sword", Zone::Battlefield);
    assert!(game.attach_equipment(game.object_ref(equipment), game.object_ref(creature)));
    checked(&mut game, Action::Pass);
    checked(&mut game, Action::Pass);
    assert_eq!(game.state.stack.len(), 1);
    let mut removed = game.clone();
    removed.move_object(equipment, Zone::Graveyard);
    settle(&mut removed);
    assert_eq!(removed.object_view(creature).name, FRONT);
    settle(&mut game);
    assert_eq!(game.object_view(creature).name, BACK);
}
