use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

#[test]
fn battle_lands_count_basic_supertypes_and_tap_for_either_printed_type() {
    let player = Player::P0;
    for (name, types, colors) in [
        (
            "Canopy Vista",
            ["Forest", "Plains"],
            [ChoiceColor::Green, ChoiceColor::White],
        ),
        (
            "Cinder Glade",
            ["Mountain", "Forest"],
            [ChoiceColor::Red, ChoiceColor::Green],
        ),
        (
            "Prairie Stream",
            ["Plains", "Island"],
            [ChoiceColor::White, ChoiceColor::Blue],
        ),
        (
            "Smoldering Marsh",
            ["Swamp", "Mountain"],
            [ChoiceColor::Black, ChoiceColor::Red],
        ),
        (
            "Sunken Hollow",
            ["Island", "Swamp"],
            [ChoiceColor::Blue, ChoiceColor::Black],
        ),
    ] {
        let mut game = scenario(player);
        put(&mut game, player, "Forest", Zone::Battlefield);
        put(&mut game, player, "Temple Garden", Zone::Battlefield);
        put(&mut game, player.other(), "Island", Zone::Battlefield);
        let land = put(&mut game, player, name, Zone::Hand);
        let mut early = game.clone();
        act(&mut early, Action::PlayLand { card: land });
        assert!(early.object_view(land).tapped, "{name}");
        put(&mut game, player, "Swamp", Zone::Battlefield);
        act(&mut game, Action::PlayLand { card: land });
        let row = game.object_view(land);
        assert!(!row.tapped, "{name}");
        assert!(types.iter().all(|subtype| row.has_subtype(subtype)));
        let first = colors[0].index().min(colors[1].index());
        for color in colors {
            let mut branch = game.clone();
            let mut expected = branch.state.players[player.index()].mana;
            expected[color.index()] += 1;
            let action = if color.index() == first {
                Action::TapMana { card: land }
            } else {
                let mut production = [0; 6];
                production[color.index()] = 1;
                Action::TapGrantedMana {
                    card: land,
                    grantor: row.reference,
                    production,
                }
            };
            act(&mut branch, action);
            assert!(branch.object_view(land).tapped);
            assert_eq!(branch.state.players[player.index()].mana, expected);
        }
    }
}

fn blighted_ability(game: &mut Game, land: CardId, target: Option<Target>) {
    act(
        game,
        Action::AnnounceActivate {
            card: land,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    if let Some(target) = target {
        act(game, Action::ChooseTarget { target });
    }
    pay(game);
    assert_eq!(game.object_view(land).zone, Zone::Graveyard);
}

#[test]
fn blighted_lands_distinguish_colorless_mana_and_their_paid_sacrifice_outcomes() {
    let player = Player::P1;
    let opponent = player.other();
    for name in [
        "Blighted Cataract",
        "Blighted Fen",
        "Blighted Gorge",
        "Blighted Steppe",
        "Blighted Woodland",
    ] {
        let mut game = scenario(player);
        let land = put(&mut game, player, name, Zone::Battlefield);
        let mut mana = game.clone();
        choose(&mut mana, |action| {
            matches!(action, Action::ActivateMana { card, production: [0, 0, 0, 0, 0, 1], .. }
                if *card == land)
        });
        assert!(mana.object_view(land).tapped);
        assert!(mana.on_battlefield(land));
        assert_eq!(mana.state.players[player.index()].mana[5], 9);
        reject(
            &mut mana,
            Action::AnnounceActivate {
                card: land,
                ability: 1,
                counter_payment: Counters::default(),
            },
        );

        let first = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
        let second = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
        put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let target =
            matches!(name, "Blighted Fen" | "Blighted Gorge").then_some(Target::Player(opponent));
        let card_count = game.state.players[player.index()].library.len();
        let untargetable = put(&mut game, player, "Temple Garden", Zone::Library);
        let basic = put(&mut game, player, "Island", Zone::Library);
        let other_basic = put(&mut game, player, "Mountain", Zone::Library);
        blighted_ability(&mut game, land, target);
        match name {
            "Blighted Cataract" => {
                settle(&mut game);
                assert_eq!(
                    game.state.players[player.index()].library.len(),
                    card_count + 1
                );
                assert_eq!(game.object_view(basic).zone, Zone::Hand);
                assert_eq!(game.object_view(other_basic).zone, Zone::Hand);
            }
            "Blighted Fen" => {
                act(&mut game, Action::Pass);
                act(&mut game, Action::Pass);
                assert_eq!(game.actor(), Some(opponent));
                let object = game.object_ref(second);
                act(&mut game, Action::Sacrifice { object });
                settle(&mut game);
                assert!(game.on_battlefield(first));
                assert_eq!(game.object_view(second).zone, Zone::Graveyard);
            }
            "Blighted Gorge" => {
                settle(&mut game);
                assert_eq!(game.state.players[opponent.index()].life, 18);
            }
            "Blighted Steppe" => {
                settle(&mut game);
                assert_eq!(game.state.players[player.index()].life, 24);
            }
            "Blighted Woodland" => {
                act(&mut game, Action::Pass);
                act(&mut game, Action::Pass);
                reject(&mut game, Action::ChooseSearch { card: untargetable });
                act(&mut game, Action::ChooseSearch { card: basic });
                act(&mut game, Action::ChooseSearch { card: other_basic });
                if game.legal_actions().contains(&Action::FinishSearch) {
                    act(&mut game, Action::FinishSearch);
                }
                settle(&mut game);
                for id in [basic, other_basic] {
                    let row = game.object_view(id);
                    assert_eq!(row.zone, Zone::Battlefield);
                    assert!(row.tapped);
                }
                assert_eq!(game.object_view(untargetable).zone, Zone::Library);
            }
            _ => unreachable!(),
        }
    }
}

#[test]
fn fertile_thicket_keeps_the_five_card_look_private_and_reveals_only_the_basic() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let outside = put(&mut game, player, "Mountain", Zone::Library);
    let [first, second, basic, nonbasic, creature] = [
        "Plains",
        "Forest",
        "Swamp",
        "Temple Garden",
        "Grizzly Bears",
    ]
    .map(|name| put(&mut game, player, name, Zone::Library));
    let thicket = put(&mut game, player, "Fertile Thicket", Zone::Hand);
    act(&mut game, Action::PlayLand { card: thicket });
    assert!(game.object_view(thicket).tapped);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);

    let mut declined = game.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    assert_eq!(declined.top_library_card(player), Some(creature));
    assert!(declined.observe(opponent).zone_reveals.is_empty());

    act(&mut game, Action::ChooseOptional { accept: true });
    let looked = game.observe(player).library_selection.unwrap();
    assert_eq!(
        looked
            .remaining
            .iter()
            .map(|row| row.id)
            .collect::<Vec<_>>(),
        [creature, nonbasic, basic, second, first]
    );
    assert!(game.observe(opponent).library_selection.is_none());
    for card in [outside, nonbasic, creature] {
        reject(&mut game, Action::SelectLibrary { card });
    }
    act(&mut game, Action::SelectLibrary { card: basic });
    act(&mut game, Action::FinishLibrarySelection);
    let reveal = game.observe(opponent).zone_reveals;
    assert_eq!(reveal.len(), 1);
    assert_eq!(reveal[0].card, Card::Swamp);
    for card in [nonbasic, first, creature, second] {
        act(&mut game, Action::OrderLibraryBottom { card });
    }
    let public = game.observe(opponent);
    assert_eq!(
        public.known_library_top[player.index()].unwrap().card,
        Card::Swamp
    );
    assert_eq!(game.top_library_card(player), Some(basic));
    assert_eq!(
        &game.state.players[player.index()].library[..4],
        &[second, creature, first, nonbasic]
    );
    game.state.objects[thicket as usize].tapped = false;
    choose(&mut game, |action| {
        matches!(action, Action::ActivateMana { card, production: [0, 0, 0, 0, 1, 0], .. }
            if *card == thicket)
    });
}

#[test]
fn shrine_counts_all_controlled_lands_and_its_two_mana_pay_only_for_colorless_spells() {
    let player = Player::P0;
    let mut game = scenario(player);
    let shrine = put(
        &mut game,
        player,
        "Shrine of the Forsaken Gods",
        Zone::Battlefield,
    );
    for name in ["Forest", "Mountain", "Island", "Plains", "Swamp"] {
        let land = put(&mut game, player, name, Zone::Battlefield);
        game.state.objects[land as usize].tapped = true;
    }
    put(&mut game, player.other(), "Forest", Zone::Battlefield);
    let mana = |ability, quantity| Action::ActivateMana {
        card: shrine,
        ability,
        production: [0, 0, 0, 0, 0, quantity],
        payment: [0; 6],
        counter_payment: Counters::default(),
    };
    assert!(game.legal_actions().contains(&mana(0, 1)));
    reject(&mut game, mana(1, 2));
    let nonbasic = put(&mut game, player, "Temple Garden", Zone::Battlefield);
    game.state.objects[nonbasic as usize].tapped = true;
    game.state.players[player.index()].mana = [0, 1, 0, 0, 0, 0];
    let devoid = put(&mut game, player, "Cultivator Drone", Zone::Hand);
    let colored = put(&mut game, player, "Divination", Zone::Hand);
    let equipment = put(&mut game, player, "Short Bow", Zone::Battlefield);
    put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    act(&mut game, mana(1, 2));
    assert_eq!(
        game.observe(player).mana_lots[0].restriction,
        ManaRestrictionView::SpellColorCount(ColorCount::Exactly(0))
    );
    reject(&mut game, Action::AnnounceCast { card: colored });
    game.state.players[player.index()].mana[1] = 0;
    reject(
        &mut game,
        Action::AnnounceActivate {
            card: equipment,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    game.state.players[player.index()].mana[1] = 1;
    cast(&mut game, devoid, None);
    settle(&mut game);
    assert_eq!(game.object_view(devoid).colors, 0);
    assert!(game.on_battlefield(devoid));
    assert!(game.observe(player).mana_lots.is_empty());
}

#[test]
fn lumbering_falls_and_shambling_vent_keep_land_types_and_mana_during_animation() {
    let player = Player::P0;
    for (name, payment, allowed, size, keyword) in [
        (
            "Lumbering Falls",
            [0, 1, 0, 0, 1, 2],
            [1, 4],
            (3, 3),
            Keywords::HEXPROOF,
        ),
        (
            "Shambling Vent",
            [1, 0, 1, 0, 0, 1],
            [0, 2],
            (2, 3),
            Keywords::LIFELINK,
        ),
    ] {
        let mut game = scenario(player);
        let land = put(&mut game, player, name, Zone::Hand);
        act(&mut game, Action::PlayLand { card: land });
        assert!(game.object_view(land).tapped);
        let activate = Action::AnnounceActivate {
            card: land,
            ability: 1,
            counter_payment: Counters::default(),
        };
        let mut short = payment;
        short[allowed[0]] -= 1;
        short[5] += 1;
        game.state.players[player.index()].mana = short;
        reject(&mut game, activate.clone());
        game.state.players[player.index()].mana = payment;
        act(&mut game, activate);
        act(&mut game, Action::PayCosts { payment });
        settle(&mut game);
        let animated = game.object_view(land);
        assert_eq!(animated.kinds, LAND_KIND | CREATURE_KIND);
        assert_eq!((animated.power, animated.toughness), size);
        assert_eq!(animated.colors, (1 << allowed[0]) | (1 << allowed[1]));
        assert!(animated.has_subtype("Elemental"));
        assert!(animated.keywords.contains(keyword));
        assert!(animated.tapped);

        game.state.objects[land as usize].tapped = false;
        game.state.objects[land as usize].summoning_sick = false;
        for color in allowed {
            let mut branch = game.clone();
            let mut production = [0; 6];
            production[color] = 1;
            act(
                &mut branch,
                Action::ActivateMana {
                    card: land,
                    ability: 0,
                    production,
                    payment: [0; 6],
                    counter_payment: Counters::default(),
                },
            );
            assert_eq!(branch.state.players[player.index()].mana, production);
        }
        game.finish_cleanup();
        let land = game.object_view(land);
        assert_eq!(land.kinds, LAND_KIND);
        assert_eq!(land.colors, 0);
        assert!(!land.has_subtype("Elemental"));
        assert!(!land.keywords.contains(keyword));
    }
}

#[test]
fn spawning_bed_sacrifices_to_create_three_scion_mana_sources() {
    let player = Player::P1;
    let mut game = scenario(player);
    let bed = put(&mut game, player, "Spawning Bed", Zone::Battlefield);
    let action = Action::AnnounceActivate {
        card: bed,
        ability: 1,
        counter_payment: Counters::default(),
    };
    let mut mana = game.clone();
    let colorless = [0, 0, 0, 0, 0, 1];
    mana.state.players[player.index()].mana = [0; 6];
    act(
        &mut mana,
        Action::ActivateMana {
            card: bed,
            ability: 0,
            production: colorless,
            payment: [0; 6],
            counter_payment: Counters::default(),
        },
    );
    assert!(mana.on_battlefield(bed) && mana.object_view(bed).tapped);
    assert_eq!(mana.state.players[player.index()].mana, colorless);
    reject(&mut mana, action.clone());

    let payment = [0, 0, 0, 0, 0, 6];
    game.state.players[player.index()].mana = payment;
    act(&mut game, action);
    act(&mut game, Action::PayCosts { payment });
    assert_eq!(game.object_view(bed).zone, Zone::Graveyard);
    assert_eq!(game.controlled_token_ids(player).count(), 0);
    settle(&mut game);
    let scions = game.controlled_token_ids(player).collect::<Vec<_>>();
    assert_eq!(scions.len(), 3);
    for id in &scions {
        let token = game.object_view(*id);
        assert_eq!((token.colors, token.power, token.toughness), (0, 1, 1));
        assert!(token.has_subtype("Eldrazi") && token.has_subtype("Scion"));
    }
    act(
        &mut game,
        Action::ActivateMana {
            card: scions[0],
            ability: 0,
            production: colorless,
            payment: [0; 6],
            counter_payment: Counters::default(),
        },
    );
    assert!(!game.on_battlefield(scions[0]));
    assert_eq!(game.controlled_token_ids(player).count(), 2);
    assert_eq!(game.state.players[player.index()].mana, colorless);
}

#[test]
fn sanctum_uses_actual_colorless_spell_mana_value_and_searches_only_for_creatures() {
    let player = Player::P0;
    let mut root = scenario(player);
    let sanctum = put(&mut root, player, "Sanctum of Ugin", Zone::Battlefield);
    let serpent = put(&mut root, player, "Stonecoil Serpent", Zone::Hand);
    let colored_spell = put(&mut root, player, "Pelakka Wurm", Zone::Hand);
    let creature = put(&mut root, player, "Circuit Mender", Zone::Library);
    let colored = put(&mut root, player, "Hill Giant", Zone::Library);
    let instant = put(&mut root, player, "Scour from Existence", Zone::Library);
    let land = put(&mut root, player, "Forest", Zone::Library);
    let mut colored_cast = root.clone();
    cast(&mut colored_cast, colored_spell, None);
    assert_eq!(colored_cast.state.stack.len(), 1);

    for x in [6, 7] {
        let mut game = root.clone();
        act(&mut game, Action::AnnounceCast { card: serpent });
        act(&mut game, Action::ChooseX { value: x });
        pay(&mut game);
        assert_eq!(game.state.stack.len(), if x == 7 { 2 } else { 1 });
        if x == 6 {
            continue;
        }
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        let mut declined = game.clone();
        act(&mut declined, Action::DeclineEffectPayment);
        assert!(declined.on_battlefield(sanctum));
        let object = game.object_ref(sanctum);
        act(&mut game, Action::Sacrifice { object });
        assert_eq!(game.object_view(sanctum).zone, Zone::Graveyard);
        assert!(game.observe(player.other()).search_choice.is_none());
        for card in [colored, instant, land] {
            reject(&mut game, Action::ChooseSearch { card });
        }
        act(&mut game, Action::ChooseSearch { card: creature });
        act(&mut game, Action::FinishSearch);
        assert_eq!(game.object_view(creature).zone, Zone::Hand);
        assert_eq!(
            game.observe(player.other()).zone_reveals[0].card.name(),
            "Circuit Mender"
        );
    }
}

#[test]
fn ally_encampment_only_spends_colored_mana_on_allies_and_returns_one_controlled_ally() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let land = put(&mut game, player, "Ally Encampment", Zone::Battlefield);
    let ally = put(&mut game, player, "Kor Scythemaster", Zone::Hand);
    let nonally_spell = put(&mut game, player, "Mighty Leap", Zone::Hand);
    let nonally = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let opposing_ally = put(&mut game, opponent, "Kor Scythemaster", Zone::Battlefield);
    let borrowed = put(&mut game, opponent, "Kor Scythemaster", Zone::Battlefield);
    game.record_control(game.object_ref(borrowed), player, None);
    let mana = |ability, production| Action::ActivateMana {
        card: land,
        ability,
        production,
        payment: [0; 6],
        counter_payment: Counters::default(),
    };
    let colorless = [0, 0, 0, 0, 0, 1];
    let mut one_colorless = game.clone();
    one_colorless.state.players[player.index()].mana = [0; 6];
    act(&mut one_colorless, mana(0, colorless));
    assert_eq!(one_colorless.state.players[player.index()].mana, colorless);
    assert!(one_colorless.observe(player).mana_lots.is_empty());

    for color in 0..5 {
        let mut branch = game.clone();
        branch.state.players[player.index()].mana = [0, 0, 0, 0, 0, 2];
        let mut production = [0; 6];
        production[color] = 1;
        act(&mut branch, mana(1, production));
        assert_eq!(
            branch.observe(player).mana_lots[0].restriction,
            ManaRestrictionView::SpellSubtype("Ally")
        );
        if color == ChoiceColor::White.index() {
            reject(
                &mut branch,
                Action::AnnounceCast {
                    card: nonally_spell,
                },
            );
            cast(&mut branch, ally, None);
            settle(&mut branch);
            assert!(branch.on_battlefield(ally));
        }
    }

    act(
        &mut game,
        Action::AnnounceActivate {
            card: land,
            ability: 2,
            counter_payment: Counters::default(),
        },
    );
    for wrong in [opposing_ally, nonally] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(wrong),
            },
        );
    }
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(borrowed),
        },
    );
    pay(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Graveyard);
    settle(&mut game);
    let returned = game.object_view(borrowed);
    assert_eq!((returned.zone, returned.owner), (Zone::Hand, opponent));
    assert!(game.on_battlefield(opposing_ally) && game.on_battlefield(nonally));
}
