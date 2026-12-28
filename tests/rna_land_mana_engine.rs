use crate::support::*;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const fn tap(program: &'static [Instruction], guard: ActivationGuard) -> ActivatedAbility {
    ActivatedAbility {
        exhaust: false,
        guard,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program,
        sorcery: false,
        once_per_turn: false,
    }
}

const PLAZA: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[tap(
        &[Instruction::AddMana(
            ManaProduction::ControlledLandManaTypes {
                gates_only: true,
                with_plus_one: None,
            },
        )],
        ActivationGuard::Always,
    )],
    ..CardRules::EMPTY
};
const REFLECTING_GATE: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[tap(
        &[Instruction::AddMana(
            ManaProduction::ControlledLandManaTypes {
                gates_only: false,
                with_plus_one: None,
            },
        )],
        ActivationGuard::Always,
    )],
    ..CardRules::EMPTY
};
const DRUID: CardRules = CardRules {
    effect: Effect::Creature(0, 2),
    activated: &[tap(
        &[Instruction::AddMana(
            ManaProduction::ControlledLandManaTypes {
                gates_only: false,
                with_plus_one: Some(3),
            },
        )],
        ActivationGuard::Always,
    )],
    ..CardRules::EMPTY
};
const RESTRICTED_GATE: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[tap(
        &[Instruction::AddMana(ManaProduction::Choice {
            mask: 0b10_0001,
            amount: 1,
        })],
        ActivationGuard::Never,
    )],
    ..CardRules::EMPTY
};

fn outputs(game: &Game, source: CardId) -> Vec<Mana> {
    let mut mana: Vec<_> = game
        .legal_actions()
        .into_iter()
        .filter_map(|action| match action {
            Action::ActivateMana {
                card, production, ..
            }
            | Action::AnnounceMana {
                card, production, ..
            } if card == source => Some(production),
            _ => None,
        })
        .collect();
    mana.sort_unstable();
    mana.dedup();
    mana
}

#[test]
fn gate_mana_types_ignore_tap_and_activation_conditions_and_see_colorless() {
    let plaza = Card::from_name("Mobilized District").unwrap();
    let restricted_gate = Card::from_name("Azorius Guildgate").unwrap();
    let _fixture = fixture_rules::activate(&[(plaza, &PLAZA), (restricted_gate, &RESTRICTED_GATE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    game.state.players[player.index()].mana = [0; 6];
    let source = spawn(&mut game, player, plaza, Zone::Battlefield);
    let gate = spawn(&mut game, player, restricted_gate, Zone::Battlefield);
    put(&mut game, player, "Island", Zone::Battlefield);
    put(
        &mut game,
        player.other(),
        "Orzhov Guildgate",
        Zone::Battlefield,
    );
    game.state.objects[gate as usize].tapped = true;
    let colorless = [0, 0, 0, 0, 0, 1];
    let white = [1, 0, 0, 0, 0, 0];
    assert_eq!(outputs(&game, source), vec![colorless, white]);
    assert!(outputs(&game, gate).is_empty());

    let before = game.snapshot();
    let menu = game.legal_actions();
    let index = menu.iter().position(|action| matches!(action,
        Action::ActivateMana { card, production, .. } if *card == source && *production == colorless
    )).unwrap();
    let mut raw = game.clone();
    act(&mut raw, menu[index].clone());
    game.apply_index(player, game.revision(), index).unwrap();
    assert_eq!(raw.snapshot(), game.snapshot());
    assert_eq!(game.state.players[player.index()].mana, colorless);
    game.restore(&before).unwrap();
    assert_eq!(outputs(&game, source), vec![colorless, white]);
    game.move_object(gate, Zone::Graveyard);
    assert_eq!(outputs(&game, source), vec![[0; 6]]);
}

#[test]
fn reflected_land_types_close_cycles_only_from_concrete_output() {
    let plaza = Card::from_name("Mobilized District").unwrap();
    let reflecting_gate = Card::from_name("Gateway Plaza").unwrap();
    let _fixture = fixture_rules::activate(&[(plaza, &PLAZA), (reflecting_gate, &REFLECTING_GATE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, plaza, Zone::Battlefield);
    let gate = spawn(&mut game, player, reflecting_gate, Zone::Battlefield);
    for card in [source, gate] {
        assert_eq!(outputs(&game, card), vec![[0; 6]]);
    }
    let land = put(&mut game, player, "Island", Zone::Battlefield);
    game.state.objects[land as usize].tapped = true;
    for card in [source, gate] {
        assert_eq!(outputs(&game, card), vec![[0, 1, 0, 0, 0, 0]]);
    }
    game.move_object(land, Zone::Graveyard);
    assert_eq!(outputs(&game, source), vec![[0; 6]]);
}

#[test]
fn reflected_druid_produces_three_of_one_type_for_spell_funding() {
    let druid = Card::from_name("Paradise Druid").unwrap();
    let _fixture = fixture_rules::activate(&[(druid, &DRUID)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, druid, Zone::Battlefield);
    game.state.objects[source as usize].summoning_sick = false;
    game.state.players[player.index()].mana = [0; 6];
    let island = put(&mut game, player, "Island", Zone::Battlefield);
    let plains = put(&mut game, player, "Plains", Zone::Battlefield);
    for land in [island, plains] {
        game.state.objects[land as usize].tapped = true;
    }
    let cloudkin = put(&mut game, player, "Cloudkin Seer", Zone::Hand);
    let announce = Action::AnnounceCast { card: cloudkin };
    reject(&mut game, announce.clone());
    game.add_counter(source, CounterKind::PlusOne, 1);
    assert_eq!(
        outputs(&game, source),
        vec![[0, 3, 0, 0, 0, 0], [3, 0, 0, 0, 0, 0]]
    );
    act(&mut game, announce);
    let blue = [0, 3, 0, 0, 0, 0];
    choose(&mut game, |action| {
        matches!(action,
            Action::ActivateMana { card, production, .. }
            | Action::AnnounceMana { card, production, .. } if *card == source && *production == blue
        )
    });
    if matches!(game.state.pending, Pending::EffectMana { .. }) {
        choose(
            &mut game,
            |action| matches!(action, Action::ChooseMana { production } if *production == blue),
        );
    }
    pay(&mut game);
    assert!(game.object_view(source).tapped);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    settle(&mut game);
    assert_eq!(game.object_view(cloudkin).zone, Zone::Battlefield);
}

#[test]
fn reflected_land_outputs_share_the_scoped_land_inventory() {
    let plaza = Card::from_name("Mobilized District").unwrap();
    let restricted_gate = Card::from_name("Azorius Guildgate").unwrap();
    let _fixture = fixture_rules::activate(&[(plaza, &PLAZA), (restricted_gate, &RESTRICTED_GATE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let sources: Vec<_> = (0..18)
        .map(|_| spawn(&mut game, player, plaza, Zone::Battlefield))
        .collect();
    for _ in 0..140 {
        spawn(&mut game, player, restricted_gate, Zone::Battlefield);
    }
    let objects = game.state.objects.len();
    let required_work = |source_count| {
        let check = |allowance| {
            Game::limit_next_legality_check(allowance);
            game.check_work(|| {
                ability_evaluation::during_visit(&game, || {
                    sources.iter().take(source_count).all(|&source| {
                        matches!(
                            ability_world::ManaInWorld::in_world(
                                PLAZA.activated[0].mana_production().unwrap(),
                                &game,
                                source,
                            ),
                            ManaProduction::Choice {
                                mask: 0b10_0001,
                                amount: 1
                            }
                        )
                    })
                })
            })
        };
        let mut lower = 0;
        let mut upper = 96 * objects;
        assert_eq!(
            check(upper),
            Some(true),
            "{source_count} actions should use one linear inventory"
        );
        while lower < upper {
            let candidate = lower + (upper - lower) / 2;
            match check(candidate) {
                Some(true) => upper = candidate,
                Some(false) => panic!("missing legal reflected mana types"),
                None => lower = candidate + 1,
            }
        }
        upper
    };
    let first = required_work(1);
    let all = required_work(sources.len());
    assert!(
        all <= first + 2 * sources.len(),
        "{all} work for all sources after {first} for one"
    );
}

#[test]
fn a_reflected_druid_sees_a_land_that_can_convert_an_artifact_to_red_mana() {
    let card = Card::from_name("Paradise Druid").unwrap();
    let _fixture = fixture_rules::activate(&[(card, &DRUID)]);
    let player = Player::P0;
    let mut game = scenario(player);
    game.state.players[player.index()].mana = [0; 6];
    let druid = spawn(&mut game, player, card, Zone::Battlefield);
    put(
        &mut game,
        player,
        "Ashaya, Soul of the Wild",
        Zone::Battlefield,
    );
    let slobad = put(&mut game, player, "Slobad, Iron Goblin", Zone::Battlefield);
    game.state.objects[slobad as usize].tapped = true;
    put(
        &mut game,
        player.other(),
        "Arcane Signet",
        Zone::Battlefield,
    );
    let mana_value_zero = spawn(
        &mut game,
        player,
        Card::from_catalogue_id(5302),
        Zone::Battlefield,
    );
    let green = [0, 0, 0, 0, 1, 0];
    let red = [0, 0, 0, 1, 0, 0];
    assert_eq!(outputs(&game, druid), vec![green]);
    let payable_object = put(&mut game, player, "Arcane Signet", Zone::Battlefield);
    assert_eq!(outputs(&game, druid), vec![green, red]);
    let old = game.snapshot();
    let menu = game.legal_actions();
    let index = menu.iter().position(|action| matches!(action,
        Action::ActivateMana { card, production, .. } if *card == druid && *production == red
    )).unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(&mut game, menu[index].clone());
    assert!(indexed.snapshot() == game.snapshot());
    let payment = game.state.players[player.index()].mana;
    assert_eq!(payment, red);
    game.restore(&old).unwrap();
    game.move_object(payable_object, Zone::Graveyard);
    assert_eq!(outputs(&game, druid), vec![green]);
    assert!(game.on_battlefield(mana_value_zero));
}

#[test]
fn reflected_land_queries_share_the_legendary_color_scan_among_land_copies() {
    let card = Card::from_name("Paradise Druid").unwrap();
    let _fixture = fixture_rules::activate(&[(card, &DRUID)]);
    let player = Player::P0;
    let needed = |lands| {
        let mut game = scenario(player);
        let source = spawn(&mut game, player, card, Zone::Battlefield);
        for _ in 0..lands {
            let land = put(&mut game, player, "Plaza of Heroes", Zone::Battlefield);
            game.state.objects[land as usize].tapped = true;
        }
        let query = |budget| {
            Game::limit_next_legality_check(budget);
            game.check_work(|| {
                ability_evaluation::during_visit(&game, || {
                    matches!(
                        ability_world::ManaInWorld::in_world(
                            DRUID.activated[0].mana_production().unwrap(),
                            &game,
                            source,
                        ),
                        ManaProduction::Choice {
                            mask: 63,
                            amount: 1
                        }
                    )
                })
            })
        };
        let mut lower = 0;
        let mut upper = 96 * game.state.objects.len();
        assert_eq!(query(upper), Some(true));
        while lower < upper {
            let budget = lower + (upper - lower) / 2;
            match query(budget) {
                Some(true) => upper = budget,
                Some(false) => panic!("no effective color was available from the copied lands"),
                None => lower = budget + 1,
            }
        }
        upper
    };
    let small = needed(16);
    let large = needed(128);
    assert!(
        large <= 8 * small,
        "16 lands used {small}, 128 used {large}"
    );
}

#[test]
fn reflected_mana_includes_a_resolved_land_activation_only_while_available() {
    let card = Card::from_name("Paradise Druid").unwrap();
    let _fixture = fixture_rules::activate(&[(card, &DRUID)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, card, Zone::Battlefield);
    let land = put(&mut game, player, "Island", Zone::Battlefield);
    put(&mut game, player, "Glorious Sunrise", Zone::Battlefield);
    let blue = [0, 1, 0, 0, 0, 0];
    let green = [0, 0, 0, 0, 1, 0];
    assert_eq!(outputs(&game, source), vec![blue]);
    game.begin_step(Step::BeginCombat);
    game.prepare_triggers();
    for _ in 0..4 {
        if matches!(game.state.pending, Pending::Modes { .. }) {
            break;
        }
        act(&mut game, Action::Pass);
    }
    act(&mut game, Action::ChooseMode { mode: 1 });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    settle(&mut game);
    assert_eq!(outputs(&game, source), vec![green, blue]);
    game.finish_cleanup();
    assert_eq!(
        ability_world::ManaInWorld::in_world(
            DRUID.activated[0].mana_production().unwrap(),
            &game,
            source,
        ),
        ManaProduction::Choice { mask: 2, amount: 1 }
    );
}

#[test]
fn reflected_mana_never_uses_hidden_or_departed_linked_exile_cards() {
    let card = Card::from_name("Paradise Druid").unwrap();
    let _fixture = fixture_rules::activate(&[(card, &DRUID)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, card, Zone::Battlefield);
    let pit = put(&mut game, player, "Pit of Offerings", Zone::Battlefield);
    let opposing_pit = put(
        &mut game,
        player.other(),
        "Pit of Offerings",
        Zone::Battlefield,
    );
    let visible = put(&mut game, player, "Negate", Zone::Exile);
    let secret = put(&mut game, player, "Shock", Zone::Exile);
    let opposing = put(&mut game, player.other(), "Murder", Zone::Exile);
    let secret_ref = game.object_ref(secret);
    game.remember_face_down_exile(secret_ref, 1 << player.index(), None);
    for (from, exiled) in [(pit, visible), (pit, secret), (opposing_pit, opposing)] {
        game.link_exile_to_ability(game.object_ref(from), None, game.object_ref(exiled));
    }
    let colorless = [0, 0, 0, 0, 0, 1];
    let blue = [0, 1, 0, 0, 0, 0];
    assert_eq!(outputs(&game, source), vec![colorless, blue]);
    let mark = game.object_ref(visible);
    game.move_object(visible, Zone::Graveyard);
    game.move_object(visible, Zone::Exile);
    assert_ne!(game.object_ref(visible), mark);
    assert_eq!(outputs(&game, source), vec![colorless]);
}

const OPPOSING_COLORS: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[tap(
        &[Instruction::AddMana(ManaProduction::LandManaColors {
            opponent: true,
        })],
        ActivationGuard::Always,
    )],
    ..CardRules::EMPTY
};

#[test]
fn reflected_colors_across_both_players_ignore_colorless_and_terminate_without_a_seed() {
    let plaza = Card::from_name("Mobilized District").unwrap();
    let gate = Card::from_name("Gateway Plaza").unwrap();
    let _fixture = fixture_rules::activate(&[(plaza, &PLAZA), (gate, &OPPOSING_COLORS)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let reflected = spawn(&mut game, p, plaza, Zone::Battlefield);
    let own = spawn(&mut game, p, gate, Zone::Battlefield);
    let other = spawn(&mut game, p.other(), gate, Zone::Battlefield);
    put(&mut game, p.other(), "Wastes", Zone::Battlefield);
    for card in [own, reflected] {
        assert_eq!(outputs(&game, card), vec![[0; 6]]);
    }
    let mine = put(&mut game, p, "Island", Zone::Battlefield);
    let theirs = put(&mut game, p.other(), "Mountain", Zone::Battlefield);
    game.state.objects[mine as usize].tapped = true;
    game.state.objects[theirs as usize].tapped = true;
    let red = [0, 0, 0, 1, 0, 0];
    let blue = [0, 1, 0, 0, 0, 0];
    for card in [own, reflected] {
        assert_eq!(outputs(&game, card), vec![red, blue]);
    }
    let checkpoint = game.snapshot();
    game.move_object(other, Zone::Graveyard);
    assert_eq!(outputs(&game, reflected), vec![red]);
    game.move_object(theirs, Zone::Graveyard);
    assert_eq!(outputs(&game, reflected), vec![[0; 6]]);
    game.restore(&checkpoint).unwrap();
    assert_eq!(outputs(&game, reflected), vec![red, blue]);
}

#[test]
fn reflected_colors_can_fund_a_spell_from_a_tapped_opposing_land_but_not_a_land_you_control() {
    const EXPLORER: CardRules = CardRules {
        effect: Effect::Creature(1, 1),
        ..OPPOSING_COLORS
    };
    let explorer = Card::from_name("Paradise Druid").unwrap();
    let _fixture = fixture_rules::activate(&[(explorer, &EXPLORER)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let source = spawn(&mut game, p, explorer, Zone::Battlefield);
    game.state.players[p.index()].mana = [0; 6];
    let land = put(&mut game, p, "Mountain", Zone::Battlefield);
    game.state.objects[land as usize].tapped = true;
    let shock = put(&mut game, p, "Shock", Zone::Hand);
    let start = Action::AnnounceCast { card: shock };
    reject(&mut game, start.clone());
    game.record_control(game.object_ref(land), p.other(), None);
    act(&mut game, start);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    let red = [0, 0, 0, 1, 0, 0];
    let mana = Action::ActivateMana {
        card: source,
        ability: 0,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production: red,
    };
    let slot = game
        .legal_actions()
        .iter()
        .position(|a| *a == mana)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(p, game.revision(), slot).unwrap();
    act(&mut game, mana);
    assert_eq!(game.snapshot(), indexed.snapshot());
    pay(&mut game);
    settle(&mut game);
    assert!(game.object_view(source).tapped);
    assert_eq!(game.state.players[p.other().index()].life, 18);
}

#[test]
fn basic_land_color_reflection_ignores_other_lands_and_closes_gate_dependencies() {
    const BASIC_COLORS: CardRules = CardRules {
        effect: Effect::Permanent,
        activated: &[tap(
            &[Instruction::AddMana(ManaProduction::BasicLandManaColors)],
            ActivationGuard::Always,
        )],
        ..CardRules::EMPTY
    };
    let plaza = Card::from_name("Mobilized District").unwrap();
    let gate = Card::from_name("Gateway Plaza").unwrap();
    let _fixture = fixture_rules::activate(&[(plaza, &PLAZA), (gate, &BASIC_COLORS)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let reflected = spawn(&mut game, p, plaza, Zone::Battlefield);
    let basic_colors = spawn(&mut game, p, gate, Zone::Battlefield);
    put(&mut game, p.other(), "Island", Zone::Battlefield);
    put(&mut game, p, "Breeding Pool", Zone::Battlefield);
    put(&mut game, p, "Wastes", Zone::Battlefield);
    for card in [reflected, basic_colors] {
        assert_eq!(outputs(&game, card), vec![[0; 6]]);
    }
    let land = put(&mut game, p, "Mountain", Zone::Battlefield);
    game.state.objects[land as usize].tapped = true;
    for card in [reflected, basic_colors] {
        assert_eq!(outputs(&game, card), vec![[0, 0, 0, 1, 0, 0]]);
    }
    game.move_object(land, Zone::Exile);
    assert_eq!(outputs(&game, reflected), vec![[0; 6]]);
}
