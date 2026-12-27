//! Played Dominaria green combat, temporary effects, and exact targeting.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const PLUS: CounterKind = CounterKind::PlusOne;

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn finish_targets(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn advance(game: &mut Game, ready: impl Fn(&Game) -> bool) {
    for _ in 0..80 {
        if ready(game) {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass
                    | Action::FinishAttackers
                    | Action::FinishBlockers
                    | Action::AssignDamage { .. }
            )
        });
    }
    panic!("requested turn or combat step did not occur");
}

fn declare(game: &mut Game, attackers: &[CardId]) {
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    advance(game, |game| game.state.pending == Pending::Attackers);
    for &card in attackers {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
}

fn reach_blockers(game: &mut Game, attacker: CardId) {
    declare(game, &[attacker]);
    advance(game, |game| game.state.pending == Pending::Blockers);
}

#[test]
fn ancient_animus_checks_the_live_legend_and_fights_with_the_added_counter() {
    let mut game = scenario(P);
    let caster = put(
        &mut game,
        P,
        "Krenko, Tin Street Kingpin",
        Zone::Battlefield,
    );
    let victim = put(&mut game, P.other(), "Bear Cub", Zone::Battlefield);
    let animus = put(&mut game, P, "Ancient Animus", Zone::Hand);
    let bounce = put(&mut game, P, "Disperse", Zone::Hand);
    announce(
        &mut game,
        animus,
        &[Target::Card(caster), Target::Card(victim)],
    );

    let mut solo = game.clone();
    cast(&mut solo, bounce, Some(Target::Card(victim)));
    settle(&mut solo);
    assert_eq!(solo.counter_count(caster, PLUS), 1);
    assert_eq!(solo.object_view(caster).damage, 0);
    assert_eq!(solo.object_view(victim).zone, Zone::Hand);

    settle(&mut game);
    assert_eq!(game.counter_count(caster, PLUS), 1);
    assert_eq!(game.object_view(caster).damage, 2);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);

    let mut ordinary = scenario(P);
    let caster = put(&mut ordinary, P, "Centaur Courser", Zone::Battlefield);
    let victim = put(&mut ordinary, P.other(), "Bear Cub", Zone::Battlefield);
    let animus = put(&mut ordinary, P, "Ancient Animus", Zone::Hand);
    announce(
        &mut ordinary,
        animus,
        &[Target::Card(caster), Target::Card(victim)],
    );
    settle(&mut ordinary);
    assert_eq!(ordinary.counter_count(caster, PLUS), 0);
    assert_eq!(ordinary.object_view(victim).zone, Zone::Graveyard);
}

#[test]
fn arbor_armament_adds_a_counter_and_temporary_reach() {
    let mut game = scenario(P);
    let creature = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let armament = put(&mut game, P, "Arbor Armament", Zone::Hand);
    cast(&mut game, armament, Some(Target::Card(creature)));
    settle(&mut game);
    assert_eq!(game.counter_count(creature, PLUS), 1);
    assert!(game.keywords(creature).contains(Keywords::REACH));
    let earlier = game.state.turn;
    advance(&mut game, |game| game.state.turn > earlier);
    assert_eq!(game.counter_count(creature, PLUS), 1);
    assert!(!game.keywords(creature).contains(Keywords::REACH));
}

#[test]
fn corrosive_ooze_destroys_the_paired_creatures_equipment_after_combat() {
    let mut game = scenario(P);
    let ooze = put(&mut game, P, "Corrosive Ooze", Zone::Battlefield);
    let bearer = put(&mut game, P.other(), "Bear Cub", Zone::Battlefield);
    let other = put(&mut game, P.other(), "Centaur Courser", Zone::Battlefield);
    let sword = put(&mut game, P.other(), "Short Sword", Zone::Battlefield);
    let unrelated = put(&mut game, P.other(), "Short Sword", Zone::Battlefield);
    let bearer_ref = game.object_ref(bearer);
    let other_ref = game.object_ref(other);
    assert!(game.attach_equipment(game.object_ref(sword), bearer_ref));
    assert!(game.attach_equipment(game.object_ref(unrelated), other_ref));

    reach_blockers(&mut game, ooze);
    act(
        &mut game,
        Action::Block {
            blocker: bearer,
            attacker: ooze,
        },
    );
    act(&mut game, Action::FinishBlockers);
    assert_eq!(game.state.stack.len(), 1);
    pass_pair(&mut game);
    advance(&mut game, |game| {
        game.state.step == Step::EndCombat && !game.state.stack.is_empty()
    });
    assert_eq!(game.object_view(ooze).zone, Zone::Graveyard);
    assert_eq!(game.object_view(sword).zone, Zone::Battlefield);
    pass_pair(&mut game);
    assert_eq!(game.object_view(sword).zone, Zone::Graveyard);
    assert_eq!(game.object_view(unrelated).attached_to, Some(other_ref));
}

#[test]
fn gaeas_protector_requires_some_legal_block() {
    let mut game = scenario(P);
    let protector = put(&mut game, P, "Gaea's Protector", Zone::Battlefield);
    let first = put(&mut game, P.other(), "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, P.other(), "Centaur Courser", Zone::Battlefield);
    reach_blockers(&mut game, protector);
    reject(&mut game, Action::FinishBlockers);
    for blocker in [first, second] {
        let mut branch = game.clone();
        act(
            &mut branch,
            Action::Block {
                blocker,
                attacker: protector,
            },
        );
        act(&mut branch, Action::FinishBlockers);
        assert!(branch.state.blocks.contains(&(blocker, protector)));
    }

    let mut without = scenario(P);
    let protector = put(&mut without, P, "Gaea's Protector", Zone::Battlefield);
    let tapped = put(&mut without, P.other(), "Bear Cub", Zone::Battlefield);
    without.state.objects[tapped as usize].tapped = true;
    reach_blockers(&mut without, protector);
    act(&mut without, Action::FinishBlockers);
}

#[test]
fn gift_of_growth_untaps_and_uses_one_printed_kicker_branch() {
    for kicked in [false, true] {
        let mut game = scenario(P);
        let spell = put(&mut game, P, "Gift of Growth", Zone::Hand);
        let bear = put(&mut game, P, "Bear Cub", Zone::Battlefield);
        game.state.objects[bear as usize].tapped = true;
        act(&mut game, Action::AnnounceCast { card: spell });
        act(&mut game, Action::ChooseKicker { pay: kicked });
        act(&mut game, target(bear));
        finish_targets(&mut game);
        pay(&mut game);
        settle(&mut game);
        let expected = if kicked { 6 } else { 4 };
        assert_eq!(stats(&game, bear), (expected, expected));
        assert!(!game.object_view(bear).tapped);
        let earlier = game.state.turn;
        advance(&mut game, |game| game.state.turn > earlier);
        assert_eq!(stats(&game, bear), (2, 2));
    }
}

#[test]
fn grunns_kicker_and_attacking_alone_use_live_power_and_toughness() {
    let mut game = scenario(P);
    let grunn = put(&mut game, P, "Grunn, the Lonely King", Zone::Hand);
    let another = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: grunn });
    act(&mut game, Action::ChooseKicker { pay: true });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(grunn, PLUS), 5);
    assert_eq!(stats(&game, grunn), (10, 10));

    let earlier = game.state.turn;
    advance(&mut game, |game| {
        game.state.active == P && game.state.turn > earlier
    });
    let mut together = game.clone();
    declare(&mut together, &[grunn, another]);
    settle(&mut together);
    assert_eq!(stats(&together, grunn), (10, 10));

    declare(&mut game, &[grunn]);
    assert_eq!(game.state.stack.len(), 1);
    game.add_counter(grunn, PLUS, 1);
    settle(&mut game);
    assert_eq!(stats(&game, grunn), (22, 22));
}

#[test]
fn pierce_the_sky_deals_seven_only_to_an_exact_flying_target() {
    let mut game = scenario(P);
    let pierce = put(&mut game, P, "Pierce the Sky", Zone::Hand);
    let flyer = put(&mut game, P.other(), "Cloudkin Seer", Zone::Battlefield);
    let ground = put(&mut game, P.other(), "Bear Cub", Zone::Battlefield);
    game.add_counter(flyer, PLUS, 7);
    act(&mut game, Action::AnnounceCast { card: pierce });
    reject(&mut game, target(ground));
    act(&mut game, target(flyer));
    finish_targets(&mut game);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(flyer).damage, 7);
    assert_eq!(game.object_view(ground).damage, 0);
}

#[test]
fn steel_leaf_champion_admits_blockers_only_above_two_power() {
    let mut game = scenario(P);
    let champion = put(&mut game, P, "Steel Leaf Champion", Zone::Battlefield);
    let two = put(&mut game, P.other(), "Bear Cub", Zone::Battlefield);
    let three = put(&mut game, P.other(), "Centaur Courser", Zone::Battlefield);
    reach_blockers(&mut game, champion);
    reject(
        &mut game,
        Action::Block {
            blocker: two,
            attacker: champion,
        },
    );
    act(
        &mut game,
        Action::Block {
            blocker: three,
            attacker: champion,
        },
    );
    act(&mut game, Action::FinishBlockers);
    assert!(game.state.blocks.contains(&(three, champion)));
}

#[test]
fn sylvan_awakening_animates_exact_controlled_lands_until_the_next_turn() {
    let mut game = scenario(P);
    let forest = put(&mut game, P, "Forest", Zone::Battlefield);
    let island = put(&mut game, P, "Island", Zone::Battlefield);
    let enemy = put(&mut game, P.other(), "Forest", Zone::Battlefield);
    let late = put(&mut game, P, "Mountain", Zone::Hand);
    let spell = put(&mut game, P, "Sylvan Awakening", Zone::Hand);
    game.state.objects[forest as usize].tapped = true;
    cast(&mut game, spell, None);
    settle(&mut game);
    for land in [forest, island] {
        let row = game.object_view(land);
        assert_eq!(row.kinds & 3, 3);
        assert!(row.has_subtype("Elemental"));
        assert_eq!((row.power, row.toughness), (2, 2));
        assert!(
            row.keywords.contains(
                Keywords::REACH
                    .union(Keywords::INDESTRUCTIBLE)
                    .union(Keywords::HASTE)
            )
        );
    }
    assert!(game.object_view(forest).tapped);
    assert!(game.object_view(forest).has_subtype("Forest"));
    let old_blue = game.state.players[P.index()].mana[1];
    act(&mut game, Action::TapMana { card: island });
    assert_eq!(game.state.players[P.index()].mana[1], old_blue + 1);
    act(&mut game, Action::PlayLand { card: late });
    for land in [enemy, late] {
        assert_eq!(game.object_view(land).kinds & 3, 2);
    }
    game.change_controller(game.object_ref(island), P.other());
    let earlier = game.state.turn;
    advance(&mut game, |game| {
        game.state.active == P.other() && game.state.turn > earlier
    });
    assert_eq!(game.object_view(island).kinds & 3, 3);
    advance(&mut game, |game| {
        game.state.active == P && game.state.turn > earlier
    });
    assert_eq!(game.object_view(island).kinds & 3, 2);
    assert_eq!(game.object_view(forest).kinds & 3, 2);
}

#[test]
fn sylvan_awakening_wide_board_checks_only_exact_animation_rows() {
    const WIDTH: usize = 96;
    let mut game = scenario(P);
    let lands: Vec<_> = (0..WIDTH)
        .map(|_| put(&mut game, P, "Forest", Zone::Battlefield))
        .collect();
    let opposing_lands: Vec<_> = (0..WIDTH)
        .map(|_| put(&mut game, P.other(), "Forest", Zone::Battlefield))
        .collect();
    let late = put(&mut game, P, "Forest", Zone::Hand);
    let awakening = put(&mut game, P, "Sylvan Awakening", Zone::Hand);
    let triumph = put(&mut game, P, "Triumph of Gerrard", Zone::Hand);
    cast(&mut game, awakening, None);
    settle(&mut game);
    act(&mut game, Action::PlayLand { card: late });

    let mut settled = game.clone();
    Game::take_animation_reads();
    settled.state_based_actions();
    let checked_sbas = Game::take_animation_reads();
    assert!(
        checked_sbas <= WIDTH * 24,
        "state-based actions inspected {checked_sbas} animation rows for {WIDTH} lands"
    );

    cast(&mut game, triumph, None);
    pass_pair(&mut game);
    Game::take_animation_reads();
    let offered = game.legal_actions();
    let reads = Game::take_animation_reads();
    let bound = WIDTH * 24;
    assert!(
        reads <= bound,
        "{reads} animation rows for {WIDTH} animated lands exceeds {bound}"
    );
    let targets: Vec<_> = offered
        .into_iter()
        .filter(|action| matches!(action, Action::ChooseTarget { .. }))
        .collect();
    assert_eq!(
        targets,
        lands.iter().copied().map(target).collect::<Vec<_>>()
    );

    let last = *lands.last().unwrap();
    reject(&mut game, target(late));
    reject(&mut game, target(opposing_lands[0]));
    act(&mut game, target(last));
    finish_targets(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(last).kinds & 3, 3);
    assert_eq!(stats(&game, last), (3, 3));
    assert_eq!(game.counter_count(last, PLUS), 1);

    let turn = game.state.turn;
    advance(&mut game, |game| {
        game.state.active == P.other() && game.state.turn > turn
    });
    assert_eq!(game.object_view(last).kinds & 3, 3);
    advance(&mut game, |game| {
        game.state.active == P && game.state.turn > turn
    });
    for land in lands.into_iter().chain(opposing_lands).chain([late]) {
        assert_eq!(game.object_view(land).kinds & 3, 2);
    }
    assert_eq!(game.counter_count(last, PLUS), 1);
}

#[test]
fn territorial_allosaurus_targets_another_creature_only_when_kicked() {
    let mut game = scenario(P);
    let dinosaur = put(&mut game, P, "Territorial Allosaurus", Zone::Hand);
    let bear = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let mut ordinary = game.clone();
    act(&mut ordinary, Action::AnnounceCast { card: dinosaur });
    act(&mut ordinary, Action::ChooseKicker { pay: false });
    pay(&mut ordinary);
    settle(&mut ordinary);
    assert_eq!(ordinary.object_view(bear).zone, Zone::Battlefield);

    act(&mut game, Action::AnnounceCast { card: dinosaur });
    act(&mut game, Action::ChooseKicker { pay: true });
    pay(&mut game);
    pass_pair(&mut game);
    reject(&mut game, target(dinosaur));
    act(&mut game, target(bear));
    finish_targets(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(bear).zone, Zone::Graveyard);
    assert_eq!(game.object_view(dinosaur).damage, 2);
}

#[test]
fn thorn_elemental_chooses_normal_or_as_unblocked_combat_damage() {
    let mut game = scenario(P);
    let thorn = put(&mut game, P, "Thorn Elemental", Zone::Battlefield);
    let bear = put(&mut game, P.other(), "Bear Cub", Zone::Battlefield);
    reach_blockers(&mut game, thorn);
    act(
        &mut game,
        Action::Block {
            blocker: bear,
            attacker: thorn,
        },
    );
    act(&mut game, Action::FinishBlockers);
    pass_pair(&mut game);
    let source = game.object_ref(thorn);
    for accept in [false, true] {
        let mut branch = game.clone();
        act(
            &mut branch,
            Action::ChooseDamageAsUnblocked { source, accept },
        );
        if branch.state.pending == Pending::Damage {
            choose(&mut branch, |action| {
                matches!(action, Action::AssignDamage { .. })
            });
        }
        assert_eq!(
            branch.state.players[P.other().index()].life,
            if accept { 13 } else { 20 }
        );
        assert_eq!(
            branch.object_view(bear).zone,
            if accept {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
        assert_eq!(branch.object_view(thorn).damage, 2);
    }
}
