//! Brawl-deck effects use explicit public Freeform designations when present.
use crate::common::*;

fn registered(name: &str) -> Game {
    let card = Card::from_name(name).unwrap();
    let mut deck = vec![Card::Forest; 6];
    deck.push(card);
    let config = Config {
        decks: [deck, vec![Card::Island; 7]],
        seed: 92,
        starting_player: P0,
        deck_rules: DeckRules::Freeform,
    };
    let mut g = Game::new_with_commanders(config, [Some(card), None]).unwrap();
    act(&mut g, Action::Keep);
    act(&mut g, Action::Keep);
    for _ in 0..10 {
        if g.state.step == Step::Main1 && g.state.pending == Pending::Priority {
            assert_eq!(g.commander(P0), Some(card));
            return g;
        }
        let action = if matches!(g.state.pending, Pending::OpeningHand { .. }) {
            Action::FinishOpeningHand
        } else {
            Action::Pass
        };
        act(&mut g, action);
    }
    panic!("opening phase did not complete");
}
fn tap(card: CardId, production: Mana) -> Action {
    Action::ActivateMana {
        card,
        ability: 0,
        payment: [0; 6],
        production,
        counter_payment: Counters::default(),
    }
}

#[test]
fn signet_and_tower_read_identity_including_symbols_outside_the_mana_cost() {
    for name in ["Arcane Signet", "Command Tower"] {
        for (legend, colors) in [
            ("Syr Gwyn, Hero of Ashvale", 0b01101),
            ("Kenrith, the Returned King", 0b11111),
            ("Karn, Living Legacy", 0),
        ] {
            let mut g = registered(legend);
            let id = put(&mut g, P0, name, Zone::Hand);
            if name == "Command Tower" {
                branch(&mut g, Action::PlayLand { card: id });
            } else {
                g.state.players[0].mana = [0, 0, 0, 0, 0, 2];
                cast(&mut g, id, None);
                settle(&mut g);
            }
            let other = put(&mut g, P1, name, Zone::Battlefield);
            for i in 0..6 {
                let mut child = g.clone();
                let mut one = [0; 6];
                one[i] = 1;
                if colors & (1 << i) == 0 {
                    reject(&mut child, tap(id, one));
                } else {
                    branch(&mut child, tap(id, one));
                    assert_eq!(child.state.players[0].mana, one);
                    assert!(child.object_view(id).tapped);
                    assert!(child.state.stack.is_empty());
                }
            }
            act(&mut g, Action::Pass);
            branch(&mut g, tap(other, [0; 6]));
            assert!(g.object_view(other).tapped);
            assert_eq!(g.state.players[1].mana, [0; 6]);
        }
        let mut g = registered("Syr Gwyn, Hero of Ashvale");
        let source = put(&mut g, P0, name, Zone::Battlefield);
        let blue = put(&mut g, P0, "Opt", Zone::Hand);
        let red = put(&mut g, P0, "Shock", Zone::Hand);
        reject(&mut g, Action::AnnounceCast { card: blue });
        branch(&mut g, Action::AnnounceCast { card: red });
        aim(&mut g, Target::Player(P1));
        reject(&mut g, tap(source, [0, 1, 0, 0, 0, 0]));
        // The automatic witness and the indexed actions must use the same
        // commander identity, even for a source with several possible colors.
        let mut assisted = g.clone();
        let attempt = g.attempt_view(P0).unwrap().attempt_id;
        let options = rustmage::AutoTapOptions::default();
        let plan = g
            .plan_mana_payment(P0, g.revision(), attempt, &options)
            .unwrap();
        let red = [0, 0, 0, 1, 0, 0];
        assert_eq!(
            plan.actions,
            [tap(source, red), Action::PayCosts { payment: red }]
        );
        assert_eq!(
            assisted.auto_pay_mana(P0, g.revision(), attempt, &options),
            Ok(plan)
        );
        branch(&mut g, tap(source, red));
        pay(&mut g);
        assert_eq!(assisted.snapshot(), g.snapshot());
        settle(&mut g);
        assert_eq!(life(&g), [20, 18]);
    }
}

#[test]
fn tome_starts_with_one_page_and_spends_it_as_a_cost_even_without_a_commander() {
    let mut g = scenario(P1);
    let tome = put(&mut g, P1, "Tome of Legends", Zone::Hand);
    let drawn = put(&mut g, P1, "Jousting Dummy", Zone::Library);
    cast(&mut g, tome, None);
    settle(&mut g);
    assert_eq!(g.counter_count(tome, CounterKind::Page), 1);
    let draw = Action::AnnounceActivate {
        card: tome,
        ability: 0,
        counter_payment: Counters::of(CounterKind::Page, 1),
    };
    reject(&mut g, activate(tome, 0));
    g.state.players[1].mana = [0, 0, 0, 0, 0, 1];
    branch(&mut g, draw.clone());
    pay(&mut g);
    assert!(g.object_view(tome).tapped);
    assert_eq!(g.counter_count(tome, CounterKind::Page), 0);
    assert_eq!(g.object_view(drawn).zone, Zone::Library);
    settle(&mut g);
    assert_eq!(g.object_view(drawn).zone, Zone::Hand);
    g.state.objects[tome as usize].tapped = false;
    g.state.players[1].mana[5] = 1;
    reject(&mut g, draw);
}

#[test]
fn tome_tracks_only_its_controllers_designation_across_entry_and_attack() {
    let mut g = registered("Syr Gwyn, Hero of Ashvale");
    let card = g.commander(P0).unwrap();
    let tome = put(&mut g, P0, "Tome of Legends", Zone::Battlefield);
    let rival = put(&mut g, P1, "Tome of Legends", Zone::Battlefield);
    let other = spawn(&mut g, P0, card, Zone::Hand);
    g.move_object(other, Zone::Battlefield);
    g.prepare_triggers();
    assert!(g.state.stack.is_empty());
    g.move_object(other, Zone::Graveyard);
    let commander = g.state.players[0].commander.unwrap().0;
    let mut entry = g.entry_move(commander, Zone::Battlefield, false);
    entry.controller = P1;
    g.stage_entries(vec![entry], None);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.counter_count(tome, CounterKind::Page), 1);
    assert_eq!(g.counter_count(rival, CounterKind::Page), 0);
    g.state.active = P1;
    g.state.priority = P1;
    g.state.objects[commander as usize].summoning_sick = false;
    attack(&mut g, &[commander]);
    assert!(!g.object_view(commander).tapped);
    settle(&mut g);
    assert_eq!(g.counter_count(tome, CounterKind::Page), 2);
    assert_eq!(g.counter_count(rival, CounterKind::Page), 0);
}

#[test]
fn gwyn_grants_equip_knight_for_zero_and_counts_each_equipped_attacker_once() {
    let mut g = scenario(P0);
    let gwyn = put(&mut g, P0, "Syr Gwyn, Hero of Ashvale", Zone::Hand);
    cast(&mut g, gwyn, None);
    settle(&mut g);
    assert_eq!(stats(&g, gwyn), (5, 5));
    assert!(
        g.keywords(gwyn)
            .contains(Keywords::VIGILANCE.union(Keywords::MENACE))
    );
    let dummy = put(&mut g, P0, "Jousting Dummy", Zone::Battlefield);
    let nonknight = put(&mut g, P0, "Bear Cub", Zone::Battlefield);
    let theirs = put(&mut g, P1, "Jousting Dummy", Zone::Battlefield);
    let enemy_gear = put(&mut g, P1, "Crystal Slipper", Zone::Battlefield);
    let grant = |g: &Game, id| Action::AnnounceSubtypeGrant {
        source: g.object_ref(id),
        grantor: g.object_ref(gwyn),
        ability: 0,
    };
    g.state.players[0].mana = [0; 6];
    reject(&mut g, activate(gwyn, 0));
    let invalid = grant(&g, enemy_gear);
    reject(&mut g, invalid);
    for recipient in [gwyn, dummy, dummy] {
        let equipment = put(&mut g, P0, "Crystal Slipper", Zone::Battlefield);
        let equip = grant(&g, equipment);
        g.state.step = Step::Upkeep;
        reject(&mut g, equip.clone());
        g.state.step = Step::Main1;
        branch(&mut g, equip);
        for id in [nonknight, theirs] {
            reject(&mut g, target(id));
        }
        aim(&mut g, Target::Card(recipient));
        if matches!(g.state.pending, Pending::PayCosts { .. }) {
            pay(&mut g);
        }
        settle(&mut g);
        assert_eq!(
            g.object_view(equipment).attached_to,
            Some(g.object_ref(recipient))
        );
        let mut gone = g.clone();
        gone.move_object(gwyn, Zone::Hand);
        let action = grant(&gone, equipment);
        reject(&mut gone, action);
    }
    // A non-Knight may still use the printed equip and also triggers Gwyn.
    let ordinary = put(&mut g, P0, "Crystal Slipper", Zone::Battlefield);
    reject(&mut g, activate(ordinary, 0));
    g.state.players[0].mana[5] = 1;
    act(&mut g, activate(ordinary, 0));
    aim(&mut g, Target::Card(nonknight));
    pay(&mut g);
    settle(&mut g);
    let bare = put(&mut g, P0, "Jousting Dummy", Zone::Battlefield);
    attack(&mut g, &[dummy, gwyn, nonknight, bare]);
    order(&mut g);
    assert_eq!(g.state.stack.len(), 3);
    assert!(!g.object_view(gwyn).tapped);
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 3);
    assert_eq!(life(&g), [17, 20]);
}

#[test]
fn commander_grants_follow_ownership_but_the_recipient_controls_each_trigger() {
    use rustmage_core::cards::authored::CardRules;
    const PROVIDER: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[
                StaticAbilityFragment::OwnedCommanderCreatureTrigger { ability: 0 },
                StaticAbilityFragment::OwnedCommanderCreatureTrigger { ability: 1 },
                StaticAbilityFragment::OwnedCommanderCreatureTrigger { ability: 2 },
            ],
        }],
        triggers: &[
            TriggeredAbility {
                condition: TriggerCondition::Granted(&TriggerCondition::SelfEnters),
                targets: TargetPlan::NONE,
                program: &[Instruction::Draw(PlayerSet::Controller, 1)],
            },
            TriggeredAbility {
                condition: TriggerCondition::Granted(&TriggerCondition::SelfLeaves),
                targets: TargetPlan::NONE,
                program: &[Instruction::Draw(PlayerSet::Controller, 1)],
            },
            TriggeredAbility {
                condition: TriggerCondition::Granted(&TriggerCondition::SelfAttacks),
                targets: TargetPlan::NONE,
                program: &[Instruction::GrantKeywords {
                    subject: Subject::Source,
                    keywords: Keywords::DOUBLE_STRIKE,
                }],
            },
        ],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &PROVIDER)]);
    let mut g = registered("Kenrith, the Returned King");
    let commander = g.state.players[0].commander.unwrap().0;
    let provider = put(&mut g, P0, "Grizzly Bears", Zone::Battlefield);
    put(&mut g, P1, "Grizzly Bears", Zone::Battlefield);
    for _ in 0..3 {
        put(&mut g, P1, "Island", Zone::Library);
    }
    let before = g.state.players[1].cards_drawn_this_turn;
    let other = put(&mut g, P0, "Kenrith, the Returned King", Zone::Hand);
    g.move_object(other, Zone::Battlefield);
    g.prepare_triggers();
    assert!(g.state.stack.is_empty());
    g.move_object(other, Zone::Graveyard);
    let mut entry = g.entry_move(commander, Zone::Battlefield, false);
    entry.controller = P1;
    g.stage_entries(vec![entry], None);
    g.prepare_triggers();
    let recipient = g.object_ref(commander);
    let grantor = g.object_ref(provider);
    let verify = |game: &Game| {
        let [trigger] = game.state.stack.as_slice() else {
            panic!("one granted trigger")
        };
        assert_eq!(trigger.controller, P1);
        assert_eq!(trigger.source.unwrap().object, recipient);
        assert_eq!(
            trigger.attachment_trigger.as_ref().unwrap().grantor,
            grantor
        );
    };
    verify(&g);
    settle(&mut g);
    assert_eq!(g.state.players[1].cards_drawn_this_turn, before + 1);

    let mut muted = g.clone();
    muted.remove_abilities_exact(&[recipient], recipient, P1, AnimationDuration::EndOfTurn);
    muted.move_object(commander, Zone::Exile);
    muted.prepare_triggers();
    assert!(muted.state.stack.is_empty());
    let mut sweep = g.clone();
    sweep.state.players[0].mana = [8; 6];
    let wrath = put(&mut sweep, P0, "Day of Judgment", Zone::Hand);
    cast(&mut sweep, wrath, None);
    pass_pair(&mut sweep);
    verify(&sweep);
    settle(&mut sweep);
    assert_eq!(sweep.state.players[1].cards_drawn_this_turn, before + 2);

    g.state.active = P1;
    g.state.priority = P1;
    g.state.objects[commander as usize].summoning_sick = false;
    attack(&mut g, &[commander]);
    verify(&g);
    settle(&mut g);
    assert!(g.keywords(commander).contains(Keywords::DOUBLE_STRIKE));
    g.begin_step(Step::Cleanup);
    g.finish_cleanup();
    assert!(!g.keywords(commander).contains(Keywords::DOUBLE_STRIKE));
}
