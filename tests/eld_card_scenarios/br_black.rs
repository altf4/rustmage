//! Black spells, permanents and their Adventures. Start from paid casts and
//! activations, with deliberately different controllers, recipients and owners.
use crate::common::*;

#[test]
fn ayara_drains_on_entry_and_only_another_black_body_can_fund_the_draw() {
    let mut g = scenario(P1);
    let ayara = put(&mut g, P1, "Ayara, First of Locthwain", Zone::Hand);
    cast(&mut g, ayara, None);
    settle(&mut g);
    assert_eq!(life(&g), [19, 21]);
    let other = put(&mut g, P1, "Vampire Nighthawk", Zone::Hand);
    cast(&mut g, other, None);
    settle(&mut g);
    assert_eq!(life(&g), [18, 22]);
    let green = put(&mut g, P1, "Grizzly Bears", Zone::Hand);
    cast(&mut g, green, None);
    settle(&mut g);
    assert_eq!(life(&g), [18, 22]);
    reject(&mut g, activate(ayara, 0));
    g.state.objects[ayara as usize].summoning_sick = false;
    branch(&mut g, activate(ayara, 0));
    for bad in [ayara, green] {
        let object = g.object_ref(bad);
        reject(&mut g, Action::ChooseAdditionalCost { object });
    }
    additional(&mut g, &[other]);
    assert!(g.object_view(ayara).tapped);
    assert_eq!(g.object_view(other).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.state.players[1].cards_drawn_this_turn, 1);
}

#[test]
fn pie_feeds_the_familiar_even_if_destruction_fails_but_not_if_the_spell_fizzles() {
    let mut g = scenario(P0);
    let familiar = put(&mut g, P0, "Cauldron Familiar", Zone::Graveyard);
    reject(&mut g, activate(familiar, 0));
    let victim = put(&mut g, P1, "Grizzly Bears", Zone::Battlefield);
    let pie = put(&mut g, P0, "Bake into a Pie", Zone::Hand);
    cast(&mut g, pie, Some(Target::Card(victim)));
    let mut stale = g.clone();
    stale.move_object(victim, Zone::Hand);
    settle(&mut stale);
    assert!(tokens(&stale, P0).is_empty());
    let mut immune = g.clone();
    immune.grant_keyword_effects(
        &[victim],
        immune.object_ref(victim),
        Keywords::INDESTRUCTIBLE,
    );
    settle(&mut immune);
    assert!(immune.on_battlefield(victim));
    assert_eq!(tokens(&immune, P0).len(), 1);
    settle(&mut g);
    assert_eq!(g.object_view(victim).zone, Zone::Graveyard);
    let food = tokens(&g, P0);
    assert_eq!(food.len(), 1);
    assert!(food[0].has_subtype("Food"));
    branch(&mut g, activate(familiar, 0));
    additional(&mut g, &[food[0].id]);
    assert!(tokens(&g, P0).is_empty());
    settle(&mut g);
    assert!(g.on_battlefield(familiar) && !g.object_view(familiar).tapped);
    assert_eq!(life(&g), [21, 19]);
}

#[test]
fn witches_target_only_a_knight_in_their_controllers_graveyard() {
    let mut g = scenario(P0);
    let knight = put(&mut g, P0, "Belle of the Brawl", Zone::Graveyard);
    let enemy = put(&mut g, P1, "Knight of Grace", Zone::Graveyard);
    let wrong = put(&mut g, P0, "Hill Giant", Zone::Graveyard);
    let witches = put(&mut g, P0, "Barrow Witches", Zone::Hand);
    cast(&mut g, witches, None);
    pass_pair(&mut g);
    for id in [enemy, wrong] {
        reject(&mut g, target(id));
    }
    branch(&mut g, target(knight));
    let mut stale = g.clone();
    stale.move_object(knight, Zone::Exile);
    stale.move_object(knight, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(knight).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(knight).zone, Zone::Hand);
}

#[test]
fn belle_bolsters_even_nonattacking_knights_and_paragon_can_flash_in_for_an_enemy_knight() {
    let mut g = scenario(P0);
    let belle = put(&mut g, P0, "Belle of the Brawl", Zone::Battlefield);
    let ally = put(&mut g, P0, "Raging Redcap", Zone::Battlefield);
    let opposing = put(&mut g, P1, "Raging Redcap", Zone::Battlefield);
    let blocker = put(&mut g, P1, "Hill Giant", Zone::Battlefield);
    assert!(g.keywords(belle).contains(Keywords::MENACE));
    attack(&mut g, &[belle]);
    settle(&mut g);
    assert_eq!(stats(&g, belle), (3, 2));
    assert_eq!(stats(&g, ally), (2, 2));
    assert_eq!(stats(&g, opposing), (1, 2));
    let mut combat = g.clone();
    pass_pair(&mut combat);
    act(
        &mut combat,
        Action::Block {
            attacker: belle,
            blocker,
        },
    );
    reject(&mut combat, Action::FinishBlockers);
    act(
        &mut combat,
        Action::Block {
            attacker: belle,
            blocker: opposing,
        },
    );
    branch(&mut combat, Action::FinishBlockers);
    let paragon = put(&mut g, P1, "Blacklance Paragon", Zone::Hand);
    act(&mut g, Action::Pass);
    cast(&mut g, paragon, None);
    pass_pair(&mut g);
    reject(&mut g, target(blocker));
    let mut own = g.clone();
    branch(&mut own, target(paragon));
    settle(&mut own);
    let granted = Keywords::DEATHTOUCH.union(Keywords::LIFELINK);
    assert!(own.keywords(paragon).contains(granted));
    branch(&mut g, target(belle));
    settle(&mut g);
    assert!(g.keywords(belle).contains(granted));
    g.finish_cleanup();
    assert!(!g.keywords(belle).intersects(granted));
    assert_eq!(stats(&g, ally), (1, 2));
}

#[test]
fn bog_naughty_sacrifices_even_a_nontoken_food_and_minus_toughness_beats_indestructible() {
    let mut g = scenario(P0);
    let faerie = put(&mut g, P0, "Bog Naughty", Zone::Hand);
    cast(&mut g, faerie, None);
    settle(&mut g);
    assert!(g.keywords(faerie).contains(Keywords::FLYING));
    let victim = put(&mut g, P1, "Hill Giant", Zone::Battlefield);
    g.grant_keyword_effects(&[victim], g.object_ref(victim), Keywords::INDESTRUCTIBLE);
    reject(&mut g, activate(faerie, 0));
    let food = put(&mut g, P0, "Gingerbrute", Zone::Battlefield);
    branch(&mut g, activate(faerie, 0));
    aim(&mut g, Target::Card(victim));
    additional(&mut g, &[food]);
    assert_eq!(g.object_view(food).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(victim).zone, Zone::Graveyard);
}

#[test]
fn cauldron_discounts_generic_mana_and_returns_the_exact_dead_body_to_the_bottom() {
    let mut g = scenario(P0);
    let bodies = [(); 6].map(|_| put(&mut g, P0, "Grizzly Bears", Zone::Graveyard));
    let cauldron = put(&mut g, P0, "The Cauldron of Eternity", Zone::Hand);
    g.state.players[0].mana = [0, 0, 1, 0, 0, 9];
    reject(&mut g, Action::AnnounceCast { card: cauldron });
    g.state.players[0].mana = [0, 0, 2, 0, 0, 0];
    cast_exact(&mut g, cauldron, None, [0, 0, 2, 0, 0, 0]);
    settle(&mut g);
    g.state.players[0].mana = [0, 0, 1, 0, 0, 2];
    let mut late = g.clone();
    late.state.step = Step::End;
    reject(&mut late, activate(cauldron, 0));
    branch(&mut g, activate(cauldron, 0));
    aim(&mut g, Target::Card(bodies[0]));
    pay(&mut g);
    assert_eq!(life(&g), [18, 20]);
    assert!(g.object_view(cauldron).tapped);
    settle(&mut g);
    assert!(g.on_battlefield(bodies[0]));
    g.move_object(bodies[0], Zone::Graveyard);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.state.players[0].library.first(), Some(&bodies[0]));
}

#[test]
fn cauldron_and_the_dead_source_share_one_graveyard_arrival_in_either_order() {
    for name in ["Murderous Rider", "Cyclopean Mummy"] {
        let mut g = scenario(P0);
        put(&mut g, P0, "The Cauldron of Eternity", Zone::Battlefield);
        let body = put(&mut g, P0, name, Zone::Battlefield);
        g.move_object(body, Zone::Graveyard);
        g.prepare_triggers();
        let choices: Vec<_> = g
            .legal_actions()
            .into_iter()
            .filter(|action| matches!(action, Action::PutTrigger { .. }))
            .collect();
        assert_eq!(choices.len(), 2);
        let mut exiles = 0;
        for first in choices {
            let mut branch_game = g.clone();
            branch(&mut branch_game, first);
            order(&mut branch_game);
            assert_eq!(branch_game.state.stack.len(), 2);
            pass_pair(&mut branch_game);
            match branch_game.object_view(body).zone {
                Zone::Library => {
                    assert_eq!(branch_game.state.players[0].library.first(), Some(&body))
                }
                Zone::Exile => exiles += 1,
                other => panic!("unexpected first destination {other:?}"),
            }
            // The second trigger cannot follow the card back to the same graveyard.
            branch_game.move_object(body, Zone::Graveyard);
            settle(&mut branch_game);
            assert_eq!(branch_game.object_view(body).zone, Zone::Graveyard);
        }
        assert_eq!(exiles, usize::from(name == "Cyclopean Mummy"));
    }
}

#[test]
fn adamant_can_return_a_freshly_milled_creature_but_the_fruit_feeds_only_its_caster() {
    for black in [2, 3] {
        let mut g = scenario(P0);
        let old = put(&mut g, P0, "Grizzly Bears", Zone::Graveyard);
        let fresh = put(&mut g, P0, "Hill Giant", Zone::Library);
        let gift = put(&mut g, P0, "Cauldron's Gift", Zone::Hand);
        cast_exact(&mut g, gift, None, [0, 0, black, 0, 0, 5 - black]);
        pass_pair(&mut g);
        assert_eq!(
            g.state.players[0].library.len(),
            if black == 3 { 5 } else { 9 }
        );
        let mut skip = g.clone();
        branch(&mut skip, Action::ChooseOptional { accept: false });
        settle(&mut skip);
        assert_eq!(skip.object_view(old).zone, Zone::Graveyard);
        branch(&mut g, Action::ChooseOptional { accept: true });
        let id = if black == 3 { fresh } else { old };
        let object = g.object_ref(id);
        branch(&mut g, Action::SelectGraveyardReturn { object });
        settle(&mut g);
        assert!(g.on_battlefield(id));
        assert_eq!(g.counter_count(id, CounterKind::PlusOne), 1);
        let fruit = put(&mut g, P0, "Foreboding Fruit", Zone::Hand);
        cast_exact(
            &mut g,
            fruit,
            Some(Target::Player(P1)),
            [0, 0, black, 0, 0, 3 - black],
        );
        settle(&mut g);
        assert_eq!(life(&g), [20, 18]);
        assert_eq!(g.state.players[1].cards_drawn_this_turn, 2);
        let food = tokens(&g, P0);
        assert_eq!(food.len(), usize::from(black == 3));
        assert!(food.iter().all(|t| t.has_subtype("Food")));
        assert!(tokens(&g, P1).is_empty());
    }
}

#[test]
fn clackbridge_gives_goats_to_the_target_and_lets_the_defender_choose_at_combat() {
    let mut g = scenario(P0);
    let troll = put(&mut g, P0, "Clackbridge Troll", Zone::Hand);
    cast(&mut g, troll, None);
    pass_pair(&mut g);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(P0),
        },
    );
    aim(&mut g, Target::Player(P1));
    settle(&mut g);
    assert!(
        g.keywords(troll)
            .contains(Keywords::HASTE.union(Keywords::TRAMPLE))
    );
    let goats = tokens(&g, P1);
    assert_eq!(goats.len(), 3);
    for goat in &goats {
        assert!(goat.has_subtype("Goat"));
        assert_eq!(goat.colors, 1);
        assert_eq!(stats(&g, goat.id), (0, 1));
    }
    g.begin_step(Step::BeginCombat);
    g.prepare_triggers();
    let mut departed = g.clone();
    departed.move_object(troll, Zone::Hand);
    pass_pair(&mut departed);
    let object = departed.object_ref(goats[0].id);
    branch(&mut departed, Action::Sacrifice { object });
    settle(&mut departed);
    assert_eq!(life(&departed), [23, 20]);
    assert_eq!(departed.state.players[0].cards_drawn_this_turn, 1);
    assert_eq!(departed.object_view(troll).zone, Zone::Hand);
    pass_pair(&mut g);
    assert_eq!(g.actor(), Some(P1));
    let mut skip = g.clone();
    branch(&mut skip, Action::DeclineEffectPayment);
    settle(&mut skip);
    assert!(!skip.object_view(troll).tapped);
    assert_eq!(life(&skip), [20, 20]);
    assert_eq!(skip.state.players[0].cards_drawn_this_turn, 0);
    let object = g.object_ref(goats[1].id);
    branch(&mut g, Action::Sacrifice { object });
    settle(&mut g);
    assert!(g.object_view(troll).tapped);
    assert_eq!(tokens(&g, P1).len(), 2);
    assert_eq!(life(&g), [23, 20]);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
}

#[test]
fn downfall_checks_mana_value_while_funeral_counts_the_graveyard_on_resolution() {
    let mut g = scenario(P0);
    let small = put(&mut g, P1, "Grizzly Bears", Zone::Battlefield);
    let exact = put(&mut g, P1, "Vampire Nighthawk", Zone::Battlefield);
    let large = put(&mut g, P0, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, P0, "Epic Downfall", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, target(small));
    aim(&mut g, Target::Card(exact));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(exact).zone, Zone::Exile);
    let spell = put(&mut g, P0, "Festive Funeral", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(large)));
    put(&mut g, P0, "Forest", Zone::Graveyard);
    settle(&mut g);
    assert_eq!(stats(&g, large), (1, 1));
    put(&mut g, P0, "Shock", Zone::Graveyard);
    assert_eq!(stats(&g, large), (1, 1));
    g.finish_cleanup();
    assert_eq!(stats(&g, large), (3, 3));
}

#[test]
fn collector_mills_both_players_only_after_combat_damage_to_a_player() {
    let mut g = scenario(P1);
    let collector = put(&mut g, P1, "Eye Collector", Zone::Battlefield);
    let other = put(&mut g, P0, "Vampire Nighthawk", Zone::Battlefield);
    assert!(g.keywords(collector).contains(Keywords::FLYING));
    let tops = [P0, P1].map(|p| put(&mut g, p, "Shock", Zone::Library));
    attack(&mut g, &[collector]);
    let mut blocked = g.clone();
    pass_pair(&mut blocked);
    act(
        &mut blocked,
        Action::Block {
            attacker: collector,
            blocker: other,
        },
    );
    act(&mut blocked, Action::FinishBlockers);
    pass_pair(&mut blocked);
    settle(&mut blocked);
    for id in tops {
        assert_eq!(blocked.object_view(id).zone, Zone::Library);
    }
    unblocked(&mut g);
    settle(&mut g);
    for id in tops {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    assert_eq!(life(&g), [19, 20]);
}

#[test]
fn forever_young_indexes_each_graveyard_target_once_during_private_ordering() {
    let mut g = scenario(P1);
    let spell = put(&mut g, P1, "Forever Young", Zone::Hand);
    let mut picked = Vec::new();
    let mut ignored = Vec::new();
    for _ in 0..32 {
        picked.push(put(&mut g, P1, "Grizzly Bears", Zone::Graveyard));
        ignored.push(put(&mut g, P1, "Hill Giant", Zone::Graveyard));
    }
    act(&mut g, Action::AnnounceCast { card: spell });
    for &id in picked.iter().rev() {
        act(&mut g, target(id));
    }
    act(&mut g, Action::FinishTargets);
    pay(&mut g);
    pass_pair(&mut g);

    let check = |g: &Game, remaining: &[CardId]| {
        Game::take_relation_reads();
        let actual = g
            .legal_actions()
            .into_iter()
            .filter_map(|action| match action {
                Action::ChooseEffectObject { object } => Some(object),
                _ => None,
            })
            .collect::<Vec<_>>();
        let reads = Game::take_relation_reads();
        assert_eq!(
            actual,
            remaining
                .iter()
                .map(|&id| g.object_ref(id))
                .collect::<Vec<_>>()
        );
        assert_eq!(reads, picked.len(), "one pass over the target list");
        assert!(g.observe(P0).effect_choice.is_none());
    };
    check(&g, &picked);
    let before = g.snapshot();
    let not_chosen = Action::ChooseEffectObject {
        object: g.object_ref(ignored[31]),
    };
    reject(&mut g, not_chosen);
    assert_eq!(g.snapshot(), before);
    select(&mut g, picked[0]);
    check(&g, &picked[1..]);
    g.restore(&before).unwrap();
    check(&g, &picked);
}

#[test]
fn forever_young_draws_after_private_ordering_and_only_fizzles_if_all_chosen_targets_are_illegal() {
    let mut g = scenario(P1);
    let spell = put(&mut g, P1, "Forever Young", Zone::Hand);
    let first = put(&mut g, P1, "Grizzly Bears", Zone::Graveyard);
    let second = put(&mut g, P1, "Hill Giant", Zone::Graveyard);
    let foreign = put(&mut g, P0, "Bear Cub", Zone::Graveyard);
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, target(foreign));
    let mut zero = g.clone();
    act(&mut zero, Action::FinishTargets);
    pay(&mut zero);
    settle(&mut zero);
    assert_eq!(zero.state.players[1].cards_drawn_this_turn, 1);
    assert_eq!(zero.object_view(first).zone, Zone::Graveyard);
    act(&mut g, target(first));
    act(&mut g, target(second));
    act(&mut g, Action::FinishTargets);
    pay(&mut g);
    let mut gone = g.clone();
    for id in [first, second] {
        gone.move_object(id, Zone::Exile);
    }
    settle(&mut gone);
    assert_eq!(gone.state.players[1].cards_drawn_this_turn, 0);
    pass_pair(&mut g);
    select(&mut g, second);
    assert!(g.observe(P0).effect_choice.is_none());
    select(&mut g, first);
    settle(&mut g);
    assert_eq!(g.object_view(second).zone, Zone::Hand);
    assert_eq!(g.state.players[1].library.last(), Some(&first));
}

#[test]
fn profane_insight_can_respond_and_leaves_the_deathtouch_knight_available() {
    let mut g = scenario(P0);
    let other = put(&mut g, P0, "Bear Cub", Zone::Hand);
    cast(&mut g, other, None);
    let knight = put(&mut g, P0, "Foulmire Knight", Zone::Hand);
    adventure(&mut g, knight, None);
    settle(&mut g);
    assert_eq!(life(&g), [19, 20]);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
    recast(&mut g, knight);
    assert!(g.keywords(knight).contains(Keywords::DEATHTOUCH));
}

#[test]
fn skewer_creates_one_food_per_creature_hit_even_when_they_both_die() {
    let mut g = scenario(P1);
    let skewer = put(&mut g, P1, "Giant's Skewer", Zone::Hand);
    let ally = put(&mut g, P1, "Grizzly Bears", Zone::Battlefield);
    let [first, second] = [(); 2].map(|_| put(&mut g, P0, "Bear Cub", Zone::Battlefield));
    cast(&mut g, skewer, None);
    settle(&mut g);
    branch(&mut g, activate(skewer, 0));
    reject(&mut g, target(first));
    aim(&mut g, Target::Card(ally));
    branch(
        &mut g,
        Action::PayCosts {
            payment: [0, 0, 0, 0, 0, 3],
        },
    );
    settle(&mut g);
    assert_eq!(stats(&g, ally), (4, 3));
    let mut direct = g.clone();
    attack(&mut direct, &[ally]);
    unblocked(&mut direct);
    settle(&mut direct);
    assert_eq!(life(&direct), [16, 20]);
    assert!(tokens(&direct, P1).is_empty());
    attack(&mut g, &[ally]);
    pass_pair(&mut g);
    for blocker in [first, second] {
        act(
            &mut g,
            Action::Block {
                attacker: ally,
                blocker,
            },
        );
    }
    act(&mut g, Action::FinishBlockers);
    pass_pair(&mut g);
    for _ in 0..4 {
        if g.state.pending != Pending::Damage {
            break;
        }
        let range = g.damage_assignment_range().unwrap();
        branch(
            &mut g,
            Action::AssignDamage {
                target: range.target,
                amount: 2,
            },
        );
    }
    order(&mut g);
    assert_eq!(g.state.stack.len(), 2);
    settle(&mut g);
    for id in [ally, first, second] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    let food = tokens(&g, P1);
    assert_eq!(food.len(), 2);
    assert!(food.iter().all(|t| t.has_subtype("Food")));
}

#[test]
fn lash_expires_but_only_adamant_adds_a_permanent_counter_to_the_paladin() {
    for black in [2, 3] {
        let mut g = scenario(P0);
        let knight = put(&mut g, P0, "Locthwain Paladin", Zone::Hand);
        cast_exact(&mut g, knight, None, [0, 0, black, 0, 0, 4 - black]);
        settle(&mut g);
        let count = i128::from(black == 3);
        assert_eq!(g.counter_count(knight, CounterKind::PlusOne), count as u64);
        assert!(g.keywords(knight).contains(Keywords::MENACE));
        let lash = put(&mut g, P0, "Lash of Thorns", Zone::Hand);
        cast(&mut g, lash, Some(Target::Card(knight)));
        settle(&mut g);
        assert_eq!(stats(&g, knight), (5 + count, 3 + count));
        assert!(g.keywords(knight).contains(Keywords::DEATHTOUCH));
        g.finish_cleanup();
        assert_eq!(stats(&g, knight), (3 + count, 2 + count));
        assert!(!g.keywords(knight).contains(Keywords::DEATHTOUCH));
    }
}

#[test]
fn lost_legion_scries_two_in_private() {
    let mut g = scenario(P0);
    let top = put(&mut g, P0, "Bear Cub", Zone::Library);
    let bottom = put(&mut g, P0, "Shock", Zone::Library);
    let spirit = put(&mut g, P0, "Lost Legion", Zone::Hand);
    cast(&mut g, spirit, None);
    pass_pair(&mut g);
    pass_pair(&mut g);
    assert_eq!(g.observe(P0).library_choice.unwrap().remaining.len(), 2);
    assert!(g.observe(P1).library_choice.is_none());
    for (card, destination) in [
        (bottom, LibraryDestination::Bottom),
        (top, LibraryDestination::Top),
    ] {
        branch(&mut g, Action::ArrangeLibrary { card, destination });
    }
    settle(&mut g);
    assert_eq!(g.state.players[0].library.first(), Some(&bottom));
    assert_eq!(g.top_library_card(P0), Some(top));
}

#[test]
fn malevolent_noble_accepts_artifacts_or_other_creatures_but_not_itself_as_a_plain_human() {
    let mut g = scenario(P1);
    let noble = put(&mut g, P1, "Malevolent Noble", Zone::Battlefield);
    reject(&mut g, activate(noble, 0));
    let artifact = put(&mut g, P1, "Giant's Skewer", Zone::Battlefield);
    let body = put(&mut g, P1, "Grizzly Bears", Zone::Battlefield);
    for (n, id) in [artifact, body].into_iter().enumerate() {
        branch(&mut g, activate(noble, 0));
        let object = g.object_ref(noble);
        reject(&mut g, Action::ChooseAdditionalCost { object });
        additional(&mut g, &[id]);
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
        assert_eq!(g.counter_count(noble, CounterKind::PlusOne), n as u64);
        settle(&mut g);
        assert_eq!(g.counter_count(noble, CounterKind::PlusOne), n as u64 + 1);
    }
    // The qualifier "another" applies only to the creature alternative.
    put(&mut g, P1, "Encroaching Mycosynth", Zone::Battlefield);
    branch(&mut g, activate(noble, 0));
    additional(&mut g, &[noble]);
    settle(&mut g);
    assert_eq!(g.object_view(noble).zone, Zone::Graveyard);
}

#[test]
fn memory_theft_discards_a_nonland_then_can_end_a_real_adventure() {
    let mut g = scenario(P1);
    let knight = put(&mut g, P1, "Foulmire Knight", Zone::Hand);
    adventure(&mut g, knight, None);
    settle(&mut g);
    let card = put(&mut g, P1, "Grizzly Bears", Zone::Hand);
    let land = put(&mut g, P1, "Swamp", Zone::Hand);
    g.state.active = P0;
    g.state.priority = P0;
    let hidden = put(&mut g, P1, "Rimrock Knight", Zone::Exile);
    g.remember_face_down_exile(g.object_ref(hidden), 1 << P1.index(), None);
    let theft = put(&mut g, P0, "Memory Theft", Zone::Hand);
    cast(&mut g, theft, Some(Target::Player(P1)));
    pass_pair(&mut g);
    assert!(g.observe(P0).known_hand.contains(&g.object_ref(land)));
    let object = g.object_ref(land);
    reject(&mut g, Action::ChooseRevealedDiscard { object });
    let object = g.object_ref(card);
    branch(&mut g, Action::ChooseRevealedDiscard { object });
    assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    let mut skip = g.clone();
    branch(&mut skip, Action::ChooseOptional { accept: false });
    settle(&mut skip);
    assert_eq!(skip.object_view(knight).zone, Zone::Exile);
    let object = g.object_ref(hidden);
    reject(&mut g, Action::ChooseEffectObject { object });
    assert!(!g.observe(P0).objects.iter().any(|o| o.id == hidden));
    select(&mut g, knight);
    settle(&mut g);
    assert_eq!(g.object_view(knight).zone, Zone::Graveyard);
    for child in [&mut g, &mut skip] {
        child.state.active = P1;
        child.state.priority = P1;
    }
    reject(&mut g, Action::AnnounceExile { card: knight });
    recast(&mut skip, knight);
}

#[test]
fn swift_end_pays_life_only_at_resolution_and_rider_bottoms_its_own_death_card() {
    for name in ["Hill Giant", "Ajani, Caller of the Pride"] {
        let mut g = scenario(P0);
        let victim = put(&mut g, P1, name, Zone::Battlefield);
        if name.starts_with("Ajani") {
            g.add_counter(victim, CounterKind::Loyalty, 4);
        }
        let rider = put(&mut g, P0, "Murderous Rider", Zone::Hand);
        adventure(&mut g, rider, Some(Target::Card(victim)));
        assert_eq!(life(&g), [20, 20]);
        let mut stale = g.clone();
        stale.move_object(victim, Zone::Exile);
        settle(&mut stale);
        assert_eq!(life(&stale), [20, 20]);
        assert_eq!(stale.object_view(rider).zone, Zone::Graveyard);
        settle(&mut g);
        assert_eq!(life(&g), [18, 20]);
        assert_eq!(g.object_view(victim).zone, Zone::Graveyard);
        recast(&mut g, rider);
        assert!(g.keywords(rider).contains(Keywords::LIFELINK));
        g.move_object(rider, Zone::Graveyard);
        g.prepare_triggers();
        let mut rescued = g.clone();
        rescued.move_object(rider, Zone::Battlefield);
        settle(&mut rescued);
        assert!(rescued.on_battlefield(rider));
        settle(&mut g);
        assert_eq!(g.state.players[0].library.first(), Some(&rider));
    }
}

#[test]
fn oathsworn_knight_attacks_if_able_and_loses_only_one_counter_even_to_an_unpreventable_hit() {
    let mut g = scenario(P0);
    let knight = put(&mut g, P0, "Oathsworn Knight", Zone::Hand);
    cast(&mut g, knight, None);
    settle(&mut g);
    assert_eq!(g.counter_count(knight, CounterKind::PlusOne), 4);
    assert_eq!(stats(&g, knight), (4, 4));
    let shock = put(&mut g, P0, "Shock", Zone::Hand);
    cast(&mut g, shock, Some(Target::Card(knight)));
    settle(&mut g);
    assert_eq!(g.counter_count(knight, CounterKind::PlusOne), 3);
    assert_eq!(g.object_view(knight).damage, 0);
    let mut bypass = g.clone();
    let giant = put(&mut bypass, P0, "Bonecrusher Giant", Zone::Hand);
    adventure(&mut bypass, giant, Some(Target::Card(knight)));
    settle(&mut bypass);
    assert_eq!(bypass.object_view(knight).zone, Zone::Graveyard);
    g.state.objects[knight as usize].summoning_sick = false;
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    reject(&mut g, Action::FinishAttackers);
    act(&mut g, Action::Attack { card: knight });
    branch(&mut g, Action::FinishAttackers);
}

#[test]
fn alter_fate_retrieves_a_creature_and_the_flying_order_cannot_block() {
    let mut g = scenario(P0);
    let knight = put(&mut g, P0, "Order of Midnight", Zone::Hand);
    let corpse = put(&mut g, P0, "Grizzly Bears", Zone::Graveyard);
    let wrong = put(&mut g, P1, "Bear Cub", Zone::Graveyard);
    let spell = put(&mut g, P0, "Shock", Zone::Graveyard);
    act(&mut g, Action::AnnounceAdventure { card: knight });
    for id in [wrong, spell] {
        reject(&mut g, target(id));
    }
    aim(&mut g, Target::Card(corpse));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(corpse).zone, Zone::Hand);
    recast(&mut g, knight);
    assert!(g.keywords(knight).contains(Keywords::FLYING));
    let attacker = put(&mut g, P1, "Vampire Nighthawk", Zone::Battlefield);
    g.state.active = P1;
    g.state.priority = P1;
    attack(&mut g, &[attacker]);
    pass_pair(&mut g);
    reject(
        &mut g,
        Action::Block {
            attacker,
            blocker: knight,
        },
    );
}

#[test]
fn pipers_rats_gain_menace_and_three_distinct_rats_buy_permanent_control() {
    let mut g = scenario(P0);
    let piper = put(&mut g, P0, "Piper of the Swarm", Zone::Battlefield);
    let victim = put(&mut g, P1, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut g, P1, "Burglar Rat", Zone::Battlefield);
    for n in 1..=3 {
        reject(&mut g, activate(piper, 1));
        branch(&mut g, activate(piper, 0));
        pay(&mut g);
        settle(&mut g);
        assert!(g.object_view(piper).tapped);
        assert_eq!(tokens(&g, P0).len(), n);
        g.state.objects[piper as usize].tapped = false;
    }
    let rats = tokens(&g, P0);
    for rat in &rats {
        assert!(rat.has_subtype("Rat") && rat.keywords.contains(Keywords::MENACE));
        assert_eq!(rat.colors, 4);
        assert_eq!(stats(&g, rat.id), (1, 1));
    }
    assert!(!g.keywords(enemy).contains(Keywords::MENACE));
    branch(&mut g, activate(piper, 1));
    aim(&mut g, Target::Card(victim));
    let object = g.object_ref(enemy);
    reject(&mut g, Action::ChooseAdditionalCost { object });
    additional(&mut g, &[rats[0].id, rats[1].id, rats[2].id]);
    assert!(tokens(&g, P0).is_empty());
    assert_eq!(g.object_view(victim).controller, P1);
    settle(&mut g);
    g.move_object(piper, Zone::Graveyard);
    g.finish_cleanup();
    assert_eq!(g.object_view(victim).controller, P0);
}

#[test]
fn rankles_eight_modes_order_discard_draw_and_sacrifice_in_printed_order() {
    let mut g = scenario(P0);
    let rankle = put(&mut g, P0, "Rankle, Master of Pranks", Zone::Hand);
    cast(&mut g, rankle, None);
    settle(&mut g);
    assert!(
        g.keywords(rankle)
            .contains(Keywords::HASTE.union(Keywords::FLYING))
    );
    let enemy = put(&mut g, P1, "Bear Cub", Zone::Battlefield);
    let cards = [P0, P1].map(|p| put(&mut g, p, "Shock", Zone::Hand));
    for p in [P0, P1] {
        put(&mut g, p, "Forest", Zone::Hand);
    }
    attack(&mut g, &[rankle]);
    unblocked(&mut g);
    assert_eq!(life(&g), [20, 17]);
    assert_eq!(
        g.legal_actions()
            .iter()
            .filter(|a| matches!(a, Action::ChooseMode { .. }))
            .count(),
        8
    );
    for mode in 0..8 {
        let mut child = g.clone();
        branch(&mut child, Action::ChooseMode { mode });
        pass_pair(&mut child);
        if mode & 1 != 0 {
            assert_eq!(life(&child), [20, 17]);
            act(&mut child, Action::Discard { card: cards[0] });
            assert_eq!(child.object_view(cards[0]).zone, Zone::Hand);
            assert!(
                !child
                    .observe(P1)
                    .known_hand
                    .contains(&child.object_ref(cards[0]))
            );
            branch(&mut child, Action::Discard { card: cards[1] });
        }
        let draw = mode & 2 != 0;
        assert_eq!(life(&child), if draw { [19, 16] } else { [20, 17] });
        for (index, card) in cards.into_iter().enumerate() {
            assert_eq!(
                child.state.players[index].cards_drawn_this_turn,
                if draw { 1 } else { 0 }
            );
            assert_eq!(
                child.object_view(card).zone,
                if mode & 1 != 0 {
                    Zone::Graveyard
                } else {
                    Zone::Hand
                }
            );
        }
        if mode & 4 != 0 {
            let object = child.object_ref(rankle);
            branch(&mut child, Action::Sacrifice { object });
            assert!(child.on_battlefield(rankle));
            let object = child.object_ref(enemy);
            branch(&mut child, Action::Sacrifice { object });
        }
        settle(&mut child);
        for id in [rankle, enemy] {
            assert_eq!(child.on_battlefield(id), mode & 4 == 0);
        }
    }
}

#[test]
fn harvest_fear_empties_two_cards_and_reaper_rechecks_the_hand_before_gaining_flying() {
    let mut g = scenario(P1);
    let reaper = put(&mut g, P1, "Reaper of Night", Zone::Hand);
    let hand = [(); 4].map(|_| put(&mut g, P0, "Swamp", Zone::Hand));
    adventure(&mut g, reaper, Some(Target::Player(P0)));
    pass_pair(&mut g);
    for card in [hand[0], hand[1]] {
        assert_eq!(g.actor(), Some(P0));
        act(&mut g, Action::Discard { card });
    }
    settle(&mut g);
    recast(&mut g, reaper);
    g.state.objects[reaper as usize].summoning_sick = false;
    let mut full = g.clone();
    put(&mut full, P0, "Shock", Zone::Hand);
    attack(&mut full, &[reaper]);
    assert!(full.state.stack.is_empty());
    attack(&mut g, &[reaper]);
    assert_eq!(g.state.stack.len(), 1);
    let mut reply = g.clone();
    put(&mut reply, P0, "Shock", Zone::Hand);
    settle(&mut reply);
    assert!(!reply.keywords(reaper).contains(Keywords::FLYING));
    settle(&mut g);
    assert!(g.keywords(reaper).contains(Keywords::FLYING));
    g.finish_cleanup();
    assert!(!g.keywords(reaper).contains(Keywords::FLYING));
}

#[test]
fn reave_soul_rechecks_the_power_boundary() {
    let mut g = scenario(P0);
    let exact = put(&mut g, P1, "Hill Giant", Zone::Battlefield);
    let large = put(&mut g, P1, "Hill Giant", Zone::Battlefield);
    g.add_counter(large, CounterKind::PlusOne, 1);
    let spell = put(&mut g, P0, "Reave Soul", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, target(large));
    aim(&mut g, Target::Card(exact));
    pay(&mut g);
    let mut saved = g.clone();
    saved.add_counter(exact, CounterKind::PlusOne, 1);
    settle(&mut saved);
    assert!(saved.on_battlefield(exact));
    settle(&mut g);
    assert_eq!(g.object_view(exact).zone, Zone::Graveyard);
}

#[test]
fn ravens_drain_per_attacker_and_curry_favor_counts_only_friendly_knights() {
    let mut g = scenario(P0);
    put(&mut g, P1, "Revenge of Ravens", Zone::Battlefield);
    put(&mut g, P1, "Knight of Grace", Zone::Battlefield);
    let team = [(); 2].map(|_| put(&mut g, P0, "Raging Redcap", Zone::Battlefield));
    let sword = put(&mut g, P0, "Smitten Swordmaster", Zone::Hand);
    adventure(&mut g, sword, None);
    settle(&mut g);
    assert_eq!(life(&g), [22, 18]);
    recast(&mut g, sword);
    assert!(g.keywords(sword).contains(Keywords::LIFELINK));
    let walker = put(&mut g, P1, "Ajani, Caller of the Pride", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 4);
    let defender = g.object_ref(walker);
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(&mut g, Action::Attack { card: team[0] });
    act(
        &mut g,
        Action::AttackPlaneswalker {
            card: team[1],
            defender,
        },
    );
    branch(&mut g, Action::FinishAttackers);
    order(&mut g);
    assert_eq!(g.state.stack.len(), 2);
    settle(&mut g);
    assert_eq!(life(&g), [20, 20]);
}

#[test]
fn specters_shriek_prices_the_actual_exile_and_keeps_unselected_own_cards_private() {
    let mut g = scenario(P1);
    let shriek = put(&mut g, P1, "Specter's Shriek", Zone::Hand);
    let spare = put(&mut g, P1, "Forest", Zone::Hand);
    let secret = put(&mut g, P1, "Bear Cub", Zone::Hand);
    let other = put(&mut g, P0, "Hill Giant", Zone::Hand);
    let black = put(&mut g, P0, "Bloodtithe Harvester", Zone::Hand);
    cast(&mut g, shriek, Some(Target::Player(P0)));
    pass_pair(&mut g);
    let [free, taxed] = [black, other].map(|id| Action::ChooseHandCard {
        object: Some(g.object_ref(id)),
    });
    let mut exempt = g.clone();
    branch(&mut exempt, free);
    settle(&mut exempt);
    assert_eq!(exempt.object_view(black).zone, Zone::Exile);
    assert_eq!(exempt.object_view(spare).zone, Zone::Hand);
    branch(&mut g, taxed);
    assert_eq!(g.actor(), Some(P1));
    assert!(g.observe(P0).effect_choice.is_none());
    let object = g.object_ref(spare);
    branch(&mut g, Action::SelectResolutionExile { object });
    settle(&mut g);
    assert_eq!(g.object_view(other).zone, Zone::Exile);
    assert_eq!(g.object_view(spare).zone, Zone::Exile);
    assert!(!g.observe(P0).known_hand.contains(&g.object_ref(secret)));
}

#[test]
fn konrad_counts_both_creature_mills_each_death_and_only_own_graveyard_departures() {
    let mut g = scenario(P0);
    let konrad = put(&mut g, P0, "Syr Konrad, the Grim", Zone::Battlefield);
    let [own, other] = [P0, P1].map(|p| put(&mut g, p, "Bear Cub", Zone::Library));
    branch(&mut g, activate(konrad, 0));
    branch(
        &mut g,
        Action::PayCosts {
            payment: [0, 0, 1, 0, 0, 1],
        },
    );
    pass_pair(&mut g);
    order(&mut g);
    assert_eq!(g.state.stack.len(), 2);
    settle(&mut g);
    assert_eq!(life(&g), [20, 18]);
    for (id, want) in [(other, 18), (own, 17)] {
        g.move_object(id, Zone::Battlefield);
        g.prepare_triggers();
        settle(&mut g);
        assert_eq!(g.state.players[1].life, want);
    }
    g.move_object(other, Zone::Graveyard);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(life(&g), [20, 16]);
    let witch = put(&mut g, P0, "Chittering Witch", Zone::Hand);
    cast(&mut g, witch, None);
    settle(&mut g);
    let rat = tokens(&g, P0).first().unwrap().id;
    g.move_object(rat, Zone::Graveyard);
    g.state_based_actions();
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(life(&g), [20, 15]);
    g.move_object(konrad, Zone::Graveyard);
    g.prepare_triggers();
    assert!(g.state.stack.is_empty());
}

#[test]
fn tempting_witch_consumes_her_food_to_drain_a_player_and_guardian_can_damage_a_hexproof_ally() {
    let mut g = scenario(P0);
    let witch = put(&mut g, P0, "Tempting Witch", Zone::Hand);
    cast(&mut g, witch, None);
    settle(&mut g);
    let food = tokens(&g, P0);
    assert_eq!(food.len(), 1);
    assert!(food[0].has_subtype("Food"));
    g.state.objects[witch as usize].summoning_sick = false;
    branch(&mut g, activate(witch, 0));
    aim(&mut g, Target::Player(P1));
    additional(&mut g, &[food[0].id]);
    assert!(g.object_view(witch).tapped);
    settle(&mut g);
    assert_eq!(life(&g), [20, 17]);
    assert!(tokens(&g, P0).is_empty());
    g.grant_keyword_effects(&[witch], g.object_ref(witch), Keywords::HEXPROOF);
    let guard = put(&mut g, P0, "Wicked Guardian", Zone::Hand);
    cast(&mut g, guard, None);
    pass_pair(&mut g);
    pass_pair(&mut g);
    let mut skip = g.clone();
    branch(&mut skip, Action::ChooseOptional { accept: false });
    settle(&mut skip);
    assert_eq!(skip.state.players[0].cards_drawn_this_turn, 0);
    select(&mut g, witch);
    settle(&mut g);
    assert_eq!(g.object_view(witch).damage, 2);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
}

#[test]
fn talisman_spends_a_wish_for_a_private_search_before_being_handed_over() {
    let mut g = scenario(P0);
    let talisman = put(&mut g, P0, "Wishclaw Talisman", Zone::Hand);
    let card = put(&mut g, P0, "Hill Giant", Zone::Library);
    cast(&mut g, talisman, None);
    settle(&mut g);
    assert_eq!(g.counter_count(talisman, CounterKind::Wish), 3);
    let action = Action::AnnounceActivate {
        card: talisman,
        ability: 0,
        counter_payment: Counters::of(CounterKind::Wish, 1),
    };
    let mut off = g.clone();
    off.state.active = P1;
    reject(&mut off, action.clone());
    branch(&mut g, action);
    pay(&mut g);
    assert_eq!(g.counter_count(talisman, CounterKind::Wish), 2);
    pass_pair(&mut g);
    assert!(g.observe(P1).search_choice.is_none());
    reject(&mut g, Action::FinishSearch);
    let rng = g.state.rng;
    branch(&mut g, Action::ChooseSearch { card });
    branch(&mut g, Action::FinishSearch);
    settle(&mut g);
    assert_ne!(g.state.rng, rng);
    assert_eq!(g.object_view(card).zone, Zone::Hand);
    assert!(!g.observe(P1).known_hand.contains(&g.object_ref(card)));
    assert_eq!(g.object_view(talisman).controller, P1);
    assert!(g.object_view(talisman).tapped);
}

#[test]
fn vengeance_weakens_the_exact_creatures_of_the_chosen_type_on_both_sides() {
    let mut g = scenario(P0);
    let allied = put(&mut g, P0, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut g, P1, "Bear Cub", Zone::Battlefield);
    let survivor = put(&mut g, P1, "Bear Cub", Zone::Battlefield);
    g.add_counter(survivor, CounterKind::PlusOne, 2);
    let spared = put(&mut g, P1, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, P0, "Witch's Vengeance", Zone::Hand);
    cast(&mut g, spell, None);
    pass_pair(&mut g);
    branch(
        &mut g,
        Action::ChooseCreatureType {
            creature_type: CreatureType::from_name("Bear").unwrap(),
        },
    );
    settle(&mut g);
    for id in [allied, other] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    assert_eq!(stats(&g, survivor), (1, 1));
    assert_eq!(stats(&g, spared), (3, 3));
    let later = put(&mut g, P1, "Bear Cub", Zone::Battlefield);
    assert_eq!(stats(&g, later), (2, 2));
    g.finish_cleanup();
    assert_eq!(stats(&g, survivor), (4, 4));
}

#[test]
fn an_unequal_power_and_toughness_target_is_rechecked_after_a_real_pump_spell() {
    use rustmage_core::cards::authored::CardRules;
    const UNEQUAL: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
                base: &TargetRule::Filtered {
                    base: &TargetRule::CREATURE,
                    predicate: &TargetPredicate::WithoutSubtype("Elf"),
                },
                predicate: &TargetPredicate::UnequalPowerAndToughness,
            })),
            &[Instruction::DESTROY],
        ),
        ..CardRules::EMPTY
    };
    let spell = Card::from_name("Reave Soul").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &UNEQUAL)]);
    let mut game = scenario(P0);
    let unequal = put(&mut game, P1, "Shambling Ghoul", Zone::Battlefield);
    let equal = put(&mut game, P1, "Grizzly Bears", Zone::Battlefield);
    let elf = put(&mut game, P1, "Elvish Visionary", Zone::Battlefield);
    game.state.objects[elf as usize].growth.toughness += 1;
    let spell = put(&mut game, P0, spell.name(), Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(&mut game, target(equal));
    reject(&mut game, target(elf));
    aim(&mut game, Target::Card(unequal));
    pay(&mut game);
    let mut puffed = game.clone();
    if puffed.actor() != Some(P1) {
        act(&mut puffed, Action::Pass);
    }
    let pump = put(&mut puffed, P1, "Infuriate", Zone::Hand);
    cast(&mut puffed, pump, Some(Target::Card(unequal)));
    settle(&mut puffed);
    settle(&mut game);
    assert_eq!(puffed.object_view(unequal).zone, Zone::Battlefield);
    let stats = puffed.stats(unequal);
    assert_eq!((stats.power, stats.toughness), (5, 5));
    assert_eq!(game.object_view(unequal).zone, Zone::Graveyard);
}
