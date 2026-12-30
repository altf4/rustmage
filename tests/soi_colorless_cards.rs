//! Shadows over Innistrad lands, artifacts and their alternate faces.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn card(g: &mut Game, name: &str, zone: Zone) -> CardId {
    spawn(g, P, Card::from_name(name).unwrap(), zone)
}

fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn mana(card: CardId, color: Option<usize>) -> Action {
    let mut production = [0; 6];
    if let Some(i) = color {
        production[i] = 1;
    }
    Action::ActivateMana {
        card,
        ability: 0,
        counter_payment: Counters::default(),
        production,
        payment: [0; 6],
    }
}

fn verify_mana(g: &Game, source: CardId, colors: &[usize]) {
    for i in 0..6 {
        let mut branch = g.clone();
        branch.state.players[0].mana = [0; 6];
        let tap = mana(source, Some(i));
        if colors.contains(&i) {
            act(&mut branch, tap.clone());
            assert_eq!(branch.state.players[0].mana[i], 1);
            assert!(branch.object_view(source).tapped);
            assert!(branch.state.stack.is_empty());
        }
        reject(&mut branch, tap);
    }
}

fn pass_pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn play_both(g: &mut Game, action: Action) {
    let before = g.snapshot();
    let p = g.actor().unwrap();
    let view = g.observe(p);
    let index = view.actions.iter().position(|a| *a == action).unwrap();
    let mut indexed = scenario(p.other());
    indexed.restore(&before).unwrap();
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    act(g, action);
    assert_eq!(indexed.snapshot(), g.snapshot());
    indexed.restore(&before).unwrap();
    assert_eq!(before, indexed.snapshot());
}

#[test]
fn reveal_lands_accept_either_subtype_and_show_only_the_selected_card() {
    for (name, first, second, colors) in [
        ("Choked Estuary", "Island", "Blood Crypt", [1, 2]),
        ("Foreboding Ruins", "Swamp", "Steam Vents", [2, 3]),
        ("Fortified Village", "Forest", "Godless Shrine", [4, 0]),
        ("Game Trail", "Mountain", "Breeding Pool", [3, 4]),
        ("Port Town", "Plains", "Watery Grave", [0, 1]),
    ] {
        let mut g = scenario(P);
        let land = card(&mut g, name, Zone::Hand);
        let other = put(&mut g, Q, first, Zone::Hand);
        let wrong = put(&mut g, P, "Hill Giant", Zone::Hand);
        let mut absent = g.clone();
        act(&mut absent, Action::PlayLand { card: land });
        if absent
            .legal_actions()
            .contains(&Action::ChooseEntryBehold { object: None })
        {
            act(&mut absent, Action::ChooseEntryBehold { object: None });
        }
        assert!(absent.object_view(land).tapped);
        let eligible = [first, second].map(|n| put(&mut g, P, n, Zone::Hand));
        act(&mut g, Action::PlayLand { card: land });
        assert!(g.observe(Q).actions.is_empty());
        for id in [other, wrong] {
            let object = Some(g.object_ref(id));
            reject(&mut g, Action::ChooseEntryBehold { object });
        }
        for selected in [None, Some(eligible[0]), Some(eligible[1])] {
            let mut b = g.clone();
            let object = selected.map(|id| b.object_ref(id));
            play_both(&mut b, Action::ChooseEntryBehold { object });
            settle(&mut b);
            assert_eq!(b.object_view(land).tapped, selected.is_none());
            for id in [eligible[0], eligible[1], wrong] {
                assert_eq!(
                    b.observe(Q).known_hand.contains(&b.object_ref(id)),
                    selected == Some(id)
                );
                assert_eq!(b.object_view(id).zone, Zone::Hand);
            }
            if selected.is_some() {
                verify_mana(&b, land, &colors);
            } else {
                reject(&mut b, mana(land, Some(colors[0])));
            }
        }
    }
}

#[test]
fn temple_only_returns_its_original_graveyard_incarnation_tapped() {
    let mut g = scenario(P);
    let land = card(&mut g, "Drownyard Temple", Zone::Hand);
    reject(&mut g, activate(land, 1));
    act(&mut g, Action::PlayLand { card: land });
    verify_mana(&g, land, &[5]);
    reject(&mut g, activate(land, 1));
    g.move_object(land, Zone::Graveyard);
    g.state.players[0].mana = [0, 0, 0, 0, 0, 2];
    reject(&mut g, activate(land, 1));
    g.state.players[0].mana[5] = 3;
    act(&mut g, activate(land, 1));
    pay(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    let mut moved = g.clone();
    moved.move_object(land, Zone::Exile);
    moved.move_object(land, Zone::Graveyard);
    settle(&mut moved);
    assert_eq!(moved.object_view(land).zone, Zone::Graveyard);
    settle(&mut g);
    assert!(g.on_battlefield(land) && g.object_view(land).tapped);
}

#[test]
fn grafstone_enters_tapped_and_only_matches_its_controllers_graveyard() {
    let mut g = scenario(P);
    let stone = card(&mut g, "Corrupted Grafstone", Zone::Hand);
    cast(&mut g, stone, None);
    settle(&mut g);
    assert!(g.object_view(stone).tapped);
    reject(&mut g, mana(stone, None));
    g.state.objects[stone as usize].tapped = false;
    put(&mut g, Q, "Forest", Zone::Graveyard);
    put(&mut g, Q, "Shock", Zone::Graveyard);
    put(&mut g, P, "Wicker Witch", Zone::Graveyard);
    verify_mana(&g, stone, &[]);
    let mut blank = g.clone();
    blank.state.players[0].mana = [0; 6];
    act(&mut blank, mana(stone, None));
    assert!(blank.object_view(stone).tapped);
    assert_eq!(blank.state.players[0].mana, [0; 6]);
    put(&mut g, P, "Dovin's Veto", Zone::Graveyard);
    reject(&mut g, mana(stone, None));
    verify_mana(&g, stone, &[0, 1]);
    play_both(&mut g, mana(stone, Some(1)));
}

#[test]
fn jar_counts_the_new_charge_before_offering_a_free_instant() {
    let mut g = scenario(P);
    let jar = card(&mut g, "Brain in a Jar", Zone::Battlefield);
    let shock = put(&mut g, P, "Shock", Zone::Hand);
    let wrong = put(&mut g, P, "Moss Viper", Zone::Hand);
    let expensive = put(&mut g, P, "Divination", Zone::Hand);
    g.state.players[0].mana = [0, 0, 0, 0, 0, 1];
    act(&mut g, activate(jar, 0));
    pay(&mut g);
    assert!(g.object_view(jar).tapped);
    pass_pair(&mut g);
    assert_eq!(g.counter_count(jar, CounterKind::Charge), 1);
    assert!(g.observe(Q).resolution_free_casts.is_none());
    for id in [wrong, expensive] {
        let object = g.object_ref(id);
        reject(
            &mut g,
            Action::CastFreeDuringResolution {
                object,
                face: CastFace::Normal,
            },
        );
    }
    let mut decline = g.clone();
    act(&mut decline, Action::FinishResolutionCasts);
    assert_eq!(decline.object_view(shock).zone, Zone::Hand);
    let object = g.object_ref(shock);
    play_both(
        &mut g,
        Action::CastFreeDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    if g.state.announcing.is_some() {
        pay(&mut g);
    }
    act(&mut g, Action::FinishResolutionCasts);
    assert_eq!(g.state.stack.last().unwrap().cast.unwrap().payment, [0; 6]);
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 18);
    assert_eq!(g.state.players[0].mana, [0; 6]);
}

#[test]
fn jar_removes_exactly_x_charges_and_scries_for_three_mana() {
    let mut g = scenario(P);
    let jar = card(&mut g, "Brain in a Jar", Zone::Battlefield);
    let top = put(&mut g, P, "Shock", Zone::Library);
    g.add_counter(jar, CounterKind::Charge, 2);
    g.state.players[0].mana = [0, 0, 0, 0, 0, 3];
    act(&mut g, activate(jar, 1));
    reject(&mut g, Action::ChooseSourceCounterAmount { amount: 3 });
    let mut zero = g.clone();
    act(&mut zero, Action::ChooseSourceCounterAmount { amount: 0 });
    pay(&mut zero);
    settle(&mut zero);
    assert_eq!(zero.counter_count(jar, CounterKind::Charge), 2);
    act(&mut g, Action::ChooseSourceCounterAmount { amount: 1 });
    pay(&mut g);
    assert_eq!(g.counter_count(jar, CounterKind::Charge), 1);
    assert!(g.object_view(jar).tapped);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    pass_pair(&mut g);
    assert!(g.observe(Q).library_choice.is_none());
    play_both(
        &mut g,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Bottom,
        },
    );
    settle(&mut g);
    assert_eq!(g.state.players[0].library[0], top);
}

fn pay_materials(g: &mut Game, materials: &[CardId]) {
    let mut paid = 0;
    for _ in 0..24 {
        if g.state.announcing.is_none() {
            assert_eq!(paid, materials.len());
            return;
        }
        if matches!(g.state.pending, Pending::AdditionalCost { .. }) {
            assert!(
                g.observe(g.actor().unwrap().other())
                    .additional_cost
                    .is_none()
            );
            let object = g.object_ref(materials[paid]);
            if paid > 0 {
                let duplicate = g.object_ref(materials[paid - 1]);
                reject(g, Action::ChooseAdditionalCost { object: duplicate });
            }
            play_both(g, Action::ChooseAdditionalCost { object });
            paid += 1;
        } else {
            choose(g, |a| {
                matches!(
                    a,
                    Action::BeginOrderedCosts
                        | Action::PayCosts { .. }
                        | Action::ChooseCastCost { .. }
                        | Action::FinishTargets
                )
            });
        }
    }
    panic!("unresolved activation {:?}", g.state.pending);
}

fn equip(g: &mut Game, source: CardId, bearer: CardId, price: u32) {
    let p = g.actor().unwrap().index();
    g.state.players[p].mana = [0, 0, 0, 0, 0, price - 1];
    reject(g, activate(source, 0));
    g.state.players[p].mana[5] = price;
    act(g, activate(source, 0));
    act(
        g,
        Action::ChooseTarget {
            target: Target::Card(bearer),
        },
    );
    pay_materials(g, &[]);
    assert_eq!(g.state.players[p].mana, [0; 6]);
    settle(g);
    assert_eq!(
        g.object_view(source).attached_to,
        Some(g.object_ref(bearer))
    );
}

#[test]
fn an_equipped_gargoyle_transforms_before_its_heirloom() {
    let mut g = scenario(P);
    let gargoyle = card(&mut g, "Thraben Gargoyle", Zone::Battlefield);
    let equipment = card(&mut g, "Neglected Heirloom", Zone::Battlefield);
    let other = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    assert!(g.keywords(gargoyle).contains(Keywords::DEFENDER));
    equip(&mut g, equipment, gargoyle, 1);
    assert_eq!(stats(&g, gargoyle), (3, 3));
    let original = [gargoyle, equipment].map(|id| g.object_ref(id));
    g.state.players[0].mana[5] = 5;
    reject(&mut g, activate(gargoyle, 0));
    g.state.players[0].mana[5] = 6;
    act(&mut g, activate(gargoyle, 0));
    pay(&mut g);
    pass_pair(&mut g);
    assert_eq!(g.object_view(gargoyle).name(), "Stonewing Antagonizer");
    assert_eq!(stats(&g, gargoyle), (5, 3));
    assert!(g.keywords(gargoyle).contains(Keywords::FLYING));
    assert!(!g.keywords(gargoyle).contains(Keywords::DEFENDER));
    assert!(!g.keywords(gargoyle).contains(Keywords::FIRST_STRIKE));
    let mut moved = g.clone();
    assert!(moved.attach_equipment(original[1], moved.object_ref(other)));
    settle(&mut moved);
    assert_eq!(stats(&moved, other), (5, 5));
    assert_eq!(stats(&moved, gargoyle), (4, 2));
    settle(&mut g);
    assert_eq!(g.object_view(equipment).name(), "Ashmouth Blade");
    assert_eq!(original, [gargoyle, equipment].map(|id| g.object_ref(id)));
    assert_eq!(stats(&g, gargoyle), (7, 5));
    assert!(g.keywords(gargoyle).contains(Keywords::FIRST_STRIKE));
    equip(&mut g, equipment, other, 3);
    assert!(!g.keywords(gargoyle).contains(Keywords::FIRST_STRIKE));
    assert!(g.keywords(other).contains(Keywords::FIRST_STRIKE));
}

#[test]
fn harvest_hand_returns_to_its_last_controller_and_scythe_grants_menace_only_to_humans() {
    let mut g = scenario(P);
    let hand = spawn(
        &mut g,
        Q,
        Card::from_name("Harvest Hand").unwrap(),
        Zone::Battlefield,
    );
    g.change_controller(g.object_ref(hand), P);
    let human = put(&mut g, P, "Thraben Inspector", Zone::Battlefield);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    assert_eq!(stats(&g, hand), (2, 2));
    let murder = put(&mut g, P, "Murder", Zone::Hand);
    cast(&mut g, murder, Some(Target::Card(hand)));
    pass_pair(&mut g);
    assert_eq!(g.object_view(hand).zone, Zone::Graveyard);
    let mut moved = g.clone();
    moved.move_object(hand, Zone::Exile);
    moved.move_object(hand, Zone::Graveyard);
    settle(&mut moved);
    assert_eq!(moved.object_view(hand).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(hand).name(), "Scrounged Scythe");
    assert_eq!(g.object_view(hand).controller, P);
    assert_eq!(g.object_view(hand).attached_to, None);
    equip(&mut g, hand, human, 2);
    assert_eq!(stats(&g, human), (2, 3));
    assert!(g.keywords(human).contains(Keywords::MENACE));
    equip(&mut g, hand, bear, 2);
    assert!(!g.keywords(human).contains(Keywords::MENACE));
    assert!(!g.keywords(bear).contains(Keywords::MENACE));
    assert_eq!(stats(&g, bear), (3, 3));
}

#[test]
fn axe_discards_instead_of_spending_mana_and_madness_is_offered_before_equipping() {
    let mut g = scenario(P);
    let axe = card(&mut g, "Murderer's Axe", Zone::Battlefield);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    reject(&mut g, activate(axe, 0));
    let discard = put(&mut g, P, "Fiery Temper", Zone::Hand);
    let keep = put(&mut g, P, "Forest", Zone::Hand);
    let mut combat = g.clone();
    combat.begin_step(Step::BeginCombat);
    combat.prepare_triggers();
    reject(&mut combat, activate(axe, 0));
    g.state.players[0].mana = [0; 6];
    act(&mut g, activate(axe, 0));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(bear),
        },
    );
    pay_materials(&mut g, &[discard]);
    assert_eq!(g.object_view(discard).zone, Zone::Exile);
    assert_eq!(g.object_view(keep).zone, Zone::Hand);
    assert_eq!(g.object_view(axe).attached_to, None);
    let mut moved = g.clone();
    moved.move_object(bear, Zone::Exile);
    settle(&mut moved);
    assert_eq!(moved.object_view(axe).attached_to, None);
    settle(&mut g);
    assert_eq!(g.object_view(discard).zone, Zone::Graveyard);
    assert_eq!(g.object_view(axe).attached_to, Some(g.object_ref(bear)));
    assert_eq!(stats(&g, bear), (4, 4));
}

#[test]
fn plate_checks_the_dying_bearers_human_type_and_graveyard_destination() {
    for (name, exile, spirit) in [
        ("Thraben Inspector", false, true),
        ("Bear Cub", false, false),
        ("Thraben Inspector", true, false),
    ] {
        let mut g = scenario(P);
        let plate = card(&mut g, "Slayer's Plate", Zone::Battlefield);
        let creature = put(&mut g, P, name, Zone::Battlefield);
        let (p, t) = stats(&g, creature);
        equip(&mut g, plate, creature, 3);
        assert_eq!(stats(&g, creature), (p + 4, t + 2));
        g.state.players[0].mana = [8; 6];
        let removal = put(
            &mut g,
            P,
            if exile { "Feed the Serpent" } else { "Murder" },
            Zone::Hand,
        );
        cast(&mut g, removal, Some(Target::Card(creature)));
        settle(&mut g);
        assert_eq!(
            g.object_view(creature).zone,
            if exile { Zone::Exile } else { Zone::Graveyard }
        );
        let tokens: Vec<_> = g.controlled_token_ids(P).collect();
        assert_eq!(tokens.len(), usize::from(spirit));
        if spirit {
            let id = tokens[0];
            assert_eq!(g.object_view(id).card, Card::from_catalogue_id(5342));
            assert_eq!(stats(&g, id), (1, 1));
            assert!(g.keywords(id).contains(Keywords::FLYING));
            assert_eq!(g.object_view(id).colors, colors::WHITE);
        }
    }
}

#[test]
fn plate_remembers_the_equipped_human_even_when_both_leave_together() {
    let mut g = scenario(P);
    let plate = card(&mut g, "Slayer's Plate", Zone::Battlefield);
    let human = put(&mut g, P, "Thraben Inspector", Zone::Battlefield);
    put(&mut g, P, "Mad Prophet", Zone::Battlefield);
    equip(&mut g, plate, human, 3);
    g.change_controller(g.object_ref(human), Q);
    assert_eq!(g.object_view(plate).attached_to, Some(g.object_ref(human)));
    g.state.players[0].mana = [3, 0, 0, 0, 0, 3];
    let wipe = put(&mut g, P, "Planar Cleansing", Zone::Hand);
    cast(&mut g, wipe, None);
    settle(&mut g);
    for id in [plate, human] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    let spirits: Vec<_> = g.controlled_token_ids(P).collect();
    assert_eq!(spirits.len(), 1);
    assert!(g.has_subtype(spirits[0], "Spirit"));
    assert_eq!(g.controlled_token_ids(Q).count(), 0);
}

fn attack(g: &mut Game, card: CardId) {
    g.begin_step(Step::BeginCombat);
    g.prepare_triggers();
    pass_pair(g);
    act(g, Action::Attack { card });
    act(g, Action::FinishAttackers);
    settle(g);
    pass_pair(g);
}

#[test]
fn key_grants_skulk_and_makes_looting_optional_after_player_damage() {
    let mut g = scenario(P);
    let key = card(&mut g, "Skeleton Key", Zone::Battlefield);
    let attacker = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let big = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let small = put(&mut g, Q, "Thraben Inspector", Zone::Battlefield);
    let kept = put(&mut g, P, "Swamp", Zone::Hand);
    let top = put(&mut g, P, "Shock", Zone::Library);
    equip(&mut g, key, attacker, 2);
    assert!(g.keywords(attacker).contains(Keywords::SKULK));
    attack(&mut g, attacker);
    reject(
        &mut g,
        Action::Block {
            attacker,
            blocker: big,
        },
    );
    let mut blocked = g.clone();
    act(
        &mut blocked,
        Action::Block {
            attacker,
            blocker: small,
        },
    );
    act(&mut blocked, Action::FinishBlockers);
    pass_pair(&mut blocked);
    assert!(blocked.state.stack.is_empty());
    act(&mut g, Action::FinishBlockers);
    pass_pair(&mut g);
    assert_eq!(g.state.players[1].life, 18);
    pass_pair(&mut g);
    let mut declined = g.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    assert_eq!(declined.object_view(top).zone, Zone::Library);
    play_both(&mut g, Action::ChooseOptional { accept: true });
    assert_eq!(g.object_view(top).zone, Zone::Hand);
    assert!(!g.observe(Q).objects.iter().any(|item| item.id == top));
    act(&mut g, Action::Discard { card: kept });
    assert_eq!(g.object_view(kept).zone, Zone::Graveyard);
}

#[test]
fn carriage_waits_for_end_of_combat_as_attacker_or_blocker() {
    for blocks in [false, true] {
        let mut g = scenario(P);
        let carriage = spawn(
            &mut g,
            if blocks { Q } else { P },
            Card::from_name("Runaway Carriage").unwrap(),
            Zone::Battlefield,
        );
        assert!(g.keywords(carriage).contains(Keywords::TRAMPLE));
        assert_eq!(stats(&g, carriage), (5, 6));
        let other = put(
            &mut g,
            if blocks { P } else { Q },
            "Bear Cub",
            Zone::Battlefield,
        );
        let (attacker, blocker) = if blocks {
            (other, carriage)
        } else {
            (carriage, other)
        };
        attack(&mut g, attacker);
        act(&mut g, Action::Block { attacker, blocker });
        act(&mut g, Action::FinishBlockers);
        settle(&mut g);
        pass_pair(&mut g);
        if !blocks {
            let range = g.damage_assignment_range().unwrap();
            assert_eq!(range.minimum, 2);
            assert_eq!(range.target, Target::Card(other));
            act(
                &mut g,
                Action::AssignDamage {
                    target: range.target,
                    amount: range.minimum,
                },
            );
        }
        assert!(g.on_battlefield(carriage));
        assert_eq!(g.state.players[1].life, if blocks { 20 } else { 17 });
        let mut moved = g.clone();
        moved.move_object(carriage, Zone::Exile);
        moved.move_object(carriage, Zone::Battlefield);
        for branch in [&mut g, &mut moved] {
            branch.begin_step(Step::EndCombat);
            branch.prepare_triggers();
            settle(branch);
        }
        assert_eq!(g.object_view(carriage).zone, Zone::Graveyard);
        assert!(moved.on_battlefield(carriage));
    }
}

#[test]
fn journal_investigates_then_trades_three_distinct_clues_for_one_private_card() {
    let mut g = scenario(P);
    let journal = card(&mut g, "Tamiyo's Journal", Zone::Battlefield);
    let knife = put(&mut g, P, "Knife", Zone::Battlefield);
    let foreign = put(&mut g, Q, "Candlestick", Zone::Battlefield);
    let treasure = spawn(&mut g, P, Card::from_catalogue_id(5302), Zone::Battlefield);
    let hidden = put(&mut g, P, "Hill Giant", Zone::Library);
    g.begin_step(Step::Upkeep);
    g.prepare_triggers();
    settle(&mut g);
    assert!(g.state.players[0].turn_facts.investigated);
    let clue = Card::from_catalogue_id(5296);
    let made = g
        .controlled_token_ids(P)
        .find(|&id| g.object_view(id).card == clue)
        .unwrap();
    reject(&mut g, activate(journal, 0));
    let third = put(&mut g, P, "Candlestick", Zone::Battlefield);
    act(&mut g, activate(journal, 0));
    for wrong in [journal, foreign, treasure] {
        let object = g.object_ref(wrong);
        reject(&mut g, Action::ChooseAdditionalCost { object });
    }
    pay_materials(&mut g, &[made, knife, third]);
    assert!(g.object_view(journal).tapped);
    for id in [knife, third] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    assert!(!g.on_battlefield(made));
    assert!(g.on_battlefield(foreign) && g.on_battlefield(treasure));
    let rng = g.state.rng;
    pass_pair(&mut g);
    assert!(g.observe(Q).search_choice.is_none());
    reject(&mut g, Action::FinishSearch);
    play_both(&mut g, Action::ChooseSearch { card: hidden });
    if g.legal_actions().contains(&Action::FinishSearch) {
        act(&mut g, Action::FinishSearch);
    }
    settle(&mut g);
    assert_ne!(rng, g.state.rng);
    assert_eq!(g.object_view(hidden).zone, Zone::Hand);
    assert!(!g.observe(Q).known_hand.contains(&g.object_ref(hidden)));
}

#[test]
fn abbey_pays_life_for_its_cleric_then_sacrifices_five_for_an_untapped_demon() {
    let mut g = scenario(P);
    let abbey = card(&mut g, "Westvale Abbey", Zone::Battlefield);
    let source = g.object_ref(abbey);
    verify_mana(&g, abbey, &[5]);
    g.state.players[0].mana = [0, 0, 0, 0, 0, 4];
    reject(&mut g, activate(abbey, 1));
    g.state.players[0].mana[5] = 5;
    act(&mut g, activate(abbey, 1));
    pay_materials(&mut g, &[]);
    assert_eq!(g.state.players[0].life, 19);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert!(g.object_view(abbey).tapped);
    settle(&mut g);
    let cleric = g.controlled_token_ids(P).next().unwrap();
    assert_eq!(stats(&g, cleric), (1, 1));
    assert_eq!(g.object_view(cleric).colors, colors::WHITE | colors::BLACK);
    assert!(g.has_subtype(cleric, "Human") && g.has_subtype(cleric, "Cleric"));
    g.finish_cleanup();
    g.finish_cleanup();
    g.begin_step(Step::Main1);
    g.state.players[0].mana = [0, 0, 0, 0, 0, 5];
    let other = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let [a, b, c] = [(); 3].map(|_| put(&mut g, P, "Bear Cub", Zone::Battlefield));
    reject(&mut g, activate(abbey, 2));
    let last = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    act(&mut g, activate(abbey, 2));
    for illegal in [abbey, other] {
        let object = g.object_ref(illegal);
        reject(&mut g, Action::ChooseAdditionalCost { object });
    }
    pay_materials(&mut g, &[a, cleric, c, last, b]);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert!(g.object_view(abbey).tapped);
    assert!(g.on_battlefield(other));
    for id in [a, b, c, last] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    assert!(!g.on_battlefield(cleric));
    let mut absent = g.clone();
    absent.move_object(abbey, Zone::Graveyard);
    settle(&mut absent);
    assert_eq!(absent.object_view(abbey).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.object_ref(abbey), source);
    let view = g.object_view(abbey);
    assert_eq!(view.name(), "Ormendahl, Profane Prince");
    assert!(!view.tapped);
    assert_eq!(view.colors, colors::BLACK);
    assert!(g.has_subtype(abbey, "Demon"));
    assert_eq!(stats(&g, abbey), (9, 7));
    assert!(
        g.keywords(abbey).contains(
            Keywords::FLYING
                .union(Keywords::LIFELINK)
                .union(Keywords::INDESTRUCTIBLE)
                .union(Keywords::HASTE)
        )
    );
}
