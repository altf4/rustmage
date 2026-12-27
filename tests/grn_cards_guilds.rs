//! Gameplay for the green, Golgari and Selesnya Guilds of Ravnica cards.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn target(game: &mut Game, card: CardId) {
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(card),
        },
    );
}

fn finish_targets(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn ability(game: &mut Game, card: CardId, index: u16) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability: index,
            counter_payment: Counters::default(),
        },
    );
}

fn activate(game: &mut Game, card: CardId, index: u16, targets: &[CardId]) {
    ability(game, card, index);
    for &recipient in targets {
        target(game, recipient);
    }
    finish_targets(game);
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn creature(game: &mut Game, name: &str) -> CardId {
    let card = put(game, P, name, Zone::Hand);
    cast(game, card, None);
    pass_pair(game);
    card
}

fn select_object(game: &mut Game, card: CardId) {
    let object = game.object_ref(card);
    act(game, Action::ChooseEffectObject { object });
}

fn tokens(game: &Game, card: u16) -> usize {
    game.controlled_token_ids(P)
        .filter(|&id| game.object_view(id).card == Card::from_catalogue_id(card))
        .count()
}

fn begin_step(game: &mut Game, step: Step) {
    game.begin_step(step);
    game.give_priority();
    game.prepare_triggers();
}

fn convoke(game: &mut Game, card: CardId, contribution: ConvokeContribution) {
    let object = game.object_ref(card);
    act(
        game,
        Action::ChooseConvoker {
            object,
            contribution,
        },
    );
}

fn cast_split(game: &mut Game, name: &str, half: SplitHalf, targets: &[CardId]) -> CardId {
    let card = put(game, P, name, Zone::Hand);
    act(
        game,
        Action::AnnounceSplit {
            card,
            half,
            method: CastMethod::Normal,
            flash_surcharge: false,
        },
    );
    if matches!(game.state.pending, Pending::SpellCost { .. }) {
        choose(game, |action| {
            matches!(action, Action::ChooseSpellCost { .. })
        });
    }
    for &recipient in targets {
        target(game, recipient);
    }
    finish_targets(game);
    pay(game);
    pass_pair(game);
    card
}

fn attack(game: &mut Game, card: CardId) {
    begin_step(game, Step::BeginCombat);
    pass_pair(game);
    choose(
        game,
        |action| matches!(action, Action::Attack { card: id, .. } if *id == card),
    );
    act(game, Action::FinishAttackers);
}

#[test]
fn convoke_creatures_pay_and_keep_their_printed_combat_abilities() {
    for (name, power, toughness, keyword, generic, green, white) in [
        ("Arboretum Elemental", 7, 5, Keywords::HEXPROOF, 7, 2, 0),
        (
            "Impervious Greatwurm",
            16,
            16,
            Keywords::INDESTRUCTIBLE,
            7,
            3,
            0,
        ),
        ("Rosemane Centaur", 4, 4, Keywords::VIGILANCE, 3, 1, 1),
        ("Siege Wurm", 5, 5, Keywords::TRAMPLE, 5, 2, 0),
    ] {
        let mut game = scenario(P);
        let green_helper = put(&mut game, P, "Bear Cub", Zone::Battlefield);
        let white_helper = put(&mut game, P, "Savannah Lions", Zone::Battlefield);
        game.state.players[P.index()].mana = [white, 0, 0, 0, green - 1, generic - 1];
        let spell = put(&mut game, P, name, Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: spell });
        act(&mut game, Action::BeginConvoke);
        convoke(&mut game, green_helper, ConvokeContribution::Green);
        convoke(&mut game, white_helper, ConvokeContribution::Generic);
        pay(&mut game);
        settle(&mut game);
        let view = game.object_view(spell);
        assert_eq!(
            (view.zone, view.power, view.toughness),
            (Zone::Battlefield, power, toughness),
            "{name}"
        );
        assert!(view.keywords.contains(keyword), "{name}");
        for helper in [green_helper, white_helper] {
            assert!(game.object_view(helper).tapped, "{name}");
        }
        assert_eq!(game.state.players[P.index()].mana, [0; 6]);
    }
}

#[test]
fn recluse_and_okapi_apply_their_combat_keywords() {
    let mut game = scenario(P);
    let okapi = creature(&mut game, "Wary Okapi");
    game.state.objects[okapi as usize].summoning_sick = false;
    attack(&mut game, okapi);
    assert!(!game.object_view(okapi).tapped);
    let mut game = scenario(P.other());
    let recluse = put(&mut game, P, "Hitchclaw Recluse", Zone::Battlefield);
    let flyer = put(
        &mut game,
        P.other(),
        "Warden of Evos Isle",
        Zone::Battlefield,
    );
    attack(&mut game, flyer);
    pass_pair(&mut game);
    choose(
        &mut game,
        |action| matches!(action, Action::Block { blocker, .. } if *blocker == recluse),
    );
    act(&mut game, Action::FinishBlockers);
    assert!(
        game.observe(P)
            .blocks
            .iter()
            .any(|&(one, two)| [one, two].contains(&recluse))
    );
}

#[test]
fn ceratok_has_its_printed_cost_and_body() {
    let mut game = scenario(P);
    game.state.players[P.index()].mana = [0, 0, 0, 0, 1, 3];
    let card = creature(&mut game, "Wild Ceratok");
    let view = game.object_view(card);
    assert_eq!(
        (view.zone, view.power, view.toughness),
        (Zone::Battlefield, 4, 3)
    );
    assert!(view.has_subtype("Rhino"));
    assert_eq!(view.keywords, Keywords::NONE);
    assert_eq!(game.state.players[P.index()].mana, [0; 6]);
}

#[test]
fn hybrid_creatures_can_pay_either_color() {
    for (name, keyword, colors) in [
        (
            "Vernadi Shieldmate",
            Keywords::VIGILANCE,
            &[(0, 1), (4, 1)][..],
        ),
        (
            "Pitiless Gorgon",
            Keywords::DEATHTOUCH,
            &[(2, 2), (4, 2)][..],
        ),
    ] {
        for &(color, amount) in colors {
            let mut game = scenario(P);
            let mut mana = [0; 6];
            mana[color] = amount;
            mana[5] = 1;
            game.state.players[P.index()].mana = mana;
            let card = put(&mut game, P, name, Zone::Hand);
            act(&mut game, Action::AnnounceCast { card });
            if matches!(game.state.pending, Pending::SpellCost { .. }) {
                choose(&mut game, |action| {
                    matches!(action, Action::ChooseSpellCost { .. })
                });
            }
            pay(&mut game);
            settle(&mut game);
            let view = game.object_view(card);
            assert_eq!((view.power, view.toughness), (2, 2), "{name}");
            assert!(view.keywords.contains(keyword));
            assert_eq!(game.state.players[P.index()].mana, [0; 6]);
        }
    }
}

#[test]
fn dissident_pumps_twice_and_sundew_can_survive_destruction() {
    let mut game = scenario(P);
    let dissident = put(&mut game, P, "Devkarin Dissident", Zone::Battlefield);
    for _ in 0..2 {
        activate(&mut game, dissident, 0, &[]);
        settle(&mut game);
    }
    assert_eq!(game.object_view(dissident).power, 6);
    game.finish_cleanup();
    assert_eq!(game.object_view(dissident).power, 2);

    let mut game = scenario(P);
    let sundew = put(&mut game, P, "Grappling Sundew", Zone::Battlefield);
    let removal = put(&mut game, P.other(), "Murder", Zone::Hand);
    assert!(
        game.object_view(sundew)
            .keywords
            .contains(Keywords::DEFENDER.union(Keywords::REACH))
    );
    activate(&mut game, sundew, 0, &[]);
    settle(&mut game);
    game.state.priority = P.other();
    cast(&mut game, removal, Some(Target::Card(sundew)));
    settle(&mut game);
    assert_eq!(game.object_view(sundew).zone, Zone::Battlefield);
    game.finish_cleanup();
    assert!(
        !game
            .object_view(sundew)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );
}

#[test]
fn whisperer_draws_on_cast_and_stray_only_when_it_enters() {
    let mut game = scenario(P);
    put(&mut game, P, "Beast Whisperer", Zone::Battlefield);
    let stray = put(&mut game, P, "Generous Stray", Zone::Hand);
    let first = put(&mut game, P, "Plains", Zone::Library);
    let second = put(&mut game, P, "Mountain", Zone::Library);
    cast(&mut game, stray, None);
    pass_pair(&mut game);
    assert_eq!(game.object_view(second).zone, Zone::Hand);
    assert_eq!(game.object_view(first).zone, Zone::Library);
    assert_eq!(game.object_view(stray).zone, Zone::Stack);
    settle(&mut game);
    assert_eq!(game.object_view(first).zone, Zone::Hand);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 2);
}

#[test]
fn beetle_can_put_the_counter_on_itself() {
    let mut game = scenario(P);
    let beetle = creature(&mut game, "Ironshell Beetle");
    target(&mut game, beetle);
    finish_targets(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(beetle, CounterKind::PlusOne), 1);
    assert_eq!(game.object_view(beetle).power, 2);
}

#[test]
fn peacemaker_and_camaraderie_apply_their_life_and_draw_effects() {
    let mut game = scenario(P);
    let other = put(&mut game, P.other(), "Bear Cub", Zone::Battlefield);
    let peacemaker = creature(&mut game, "Centaur Peacemaker");
    settle(&mut game);
    assert_eq!(
        [game.state.players[0].life, game.state.players[1].life],
        [24, 24]
    );
    let friend = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let spell = put(&mut game, P, "Camaraderie", Zone::Hand);
    cast(&mut game, spell, None);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 26);
    assert_eq!(game.state.players[P.other().index()].life, 24);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 2);
    assert_eq!(game.object_view(peacemaker).power, 4);
    assert_eq!(game.object_view(friend).power, 3);
    assert_eq!(game.object_view(other).power, 2);
}

#[test]
fn district_guide_takes_a_gate_or_declines_the_search() {
    let mut game = scenario(P);
    let gate = put(&mut game, P, "Golgari Guildgate", Zone::Library);
    let invalid = put(&mut game, P, "Breeding Pool", Zone::Library);
    creature(&mut game, "District Guide");
    pass_pair(&mut game);
    let branch = game.snapshot();
    act(&mut game, Action::ChooseOptional { accept: false });
    assert_eq!(game.top_library_card(P), Some(invalid));
    game.restore(&branch).unwrap();
    act(&mut game, Action::ChooseOptional { accept: true });
    assert!(
        game.legal_actions()
            .iter()
            .all(|action| !matches!(action, Action::ChooseSearch { card } if *card == invalid))
    );
    act(&mut game, Action::ChooseSearch { card: gate });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    settle(&mut game);
    assert_eq!(game.object_view(gate).zone, Zone::Hand);
}

#[test]
fn undergrowth_entries_and_gain_count_actual_graveyard_creatures() {
    let mut game = scenario(P);
    let own = put(&mut game, P, "Bear Cub", Zone::Graveyard);
    put(&mut game, P, "Grizzly Bears", Zone::Graveyard);
    put(&mut game, P, "Opt", Zone::Graveyard);
    put(&mut game, P.other(), "Hill Giant", Zone::Graveyard);
    let raiders = creature(&mut game, "Golgari Raiders");
    assert_eq!(game.counter_count(raiders, CounterKind::PlusOne), 2);
    assert!(game.object_view(raiders).keywords.contains(Keywords::HASTE));
    let lurcher = creature(&mut game, "Rhizome Lurcher");
    assert_eq!(
        (
            game.object_view(lurcher).power,
            game.counter_count(lurcher, CounterKind::PlusOne)
        ),
        (4, 2)
    );
    creature(&mut game, "Kraul Foragers");
    game.move_object(own, Zone::Exile);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 21);
}

#[test]
fn cavalier_and_guildmage_create_vigilant_elf_knights() {
    let mut game = scenario(P);
    let guildmage = put(&mut game, P, "Conclave Guildmage", Zone::Battlefield);
    let cavalier = put(&mut game, P, "Conclave Cavalier", Zone::Battlefield);
    assert!(
        game.object_view(cavalier)
            .keywords
            .contains(Keywords::VIGILANCE)
    );
    activate(&mut game, guildmage, 0, &[]);
    settle(&mut game);
    assert!(
        game.object_view(cavalier)
            .keywords
            .contains(Keywords::TRAMPLE)
    );
    let late = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    assert!(!game.object_view(late).keywords.contains(Keywords::TRAMPLE));
    game.state.objects[guildmage as usize].tapped = false;
    activate(&mut game, guildmage, 1, &[]);
    settle(&mut game);
    assert_eq!(tokens(&game, 11680), 1);
    game.move_object(cavalier, Zone::Graveyard);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(tokens(&game, 11680), 3);
    for id in game.controlled_token_ids(P) {
        let view = game.object_view(id);
        assert_eq!((view.power, view.toughness), (2, 2));
        assert!(view.has_subtype("Elf") && view.has_subtype("Knight"));
        assert!(view.keywords.contains(Keywords::VIGILANCE));
    }
}

#[test]
fn emmara_triggers_from_convoke_and_join_shields_untaps_its_exact_cohort() {
    let mut game = scenario(P);
    let emmara = put(
        &mut game,
        P,
        "Emmara, Soul of the Accord",
        Zone::Battlefield,
    );
    let friend = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, P.other(), "Bear Cub", Zone::Battlefield);
    game.state.objects[emmara as usize].summoning_sick = true;
    let favor = put(&mut game, P, "Pack's Favor", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: favor });
    target(&mut game, friend);
    finish_targets(&mut game);
    act(&mut game, Action::BeginConvoke);
    convoke(&mut game, emmara, ConvokeContribution::Green);
    pay(&mut game);
    settle(&mut game);
    assert!(game.object_view(emmara).tapped);
    assert_eq!(tokens(&game, 6078), 1);

    game.state.objects[friend as usize].tapped = true;
    game.add_counter(friend, CounterKind::Stun, 1);
    let shields = put(&mut game, P, "Join Shields", Zone::Hand);
    cast(&mut game, shields, None);
    settle(&mut game);
    assert!(!game.object_view(emmara).tapped);
    assert!(game.object_view(friend).tapped);
    assert_eq!(game.counter_count(friend, CounterKind::Stun), 0);
    for id in game.controlled_token_ids(P).chain([emmara, friend]) {
        assert!(
            game.object_view(id)
                .keywords
                .contains(Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE))
        );
    }
    assert!(
        !game
            .object_view(enemy)
            .keywords
            .contains(Keywords::HEXPROOF)
    );
}

#[test]
fn trooper_and_charnel_troll_require_creature_cards() {
    let mut game = scenario(P);
    let troll = put(&mut game, P, "Charnel Troll", Zone::Battlefield);
    let trooper = put(&mut game, P, "Erstwhile Trooper", Zone::Battlefield);
    let bear = put(&mut game, P, "Bear Cub", Zone::Hand);
    let giant = put(&mut game, P, "Hill Giant", Zone::Hand);
    let land = put(&mut game, P, "Forest", Zone::Hand);
    ability(&mut game, troll, 0);
    let discard = |game: &Game, card| Action::ChooseAdditionalCost {
        object: game.object_ref(card),
    };
    let invalid = discard(&game, land);
    assert!(!game.legal_actions().contains(&invalid));
    let action = discard(&game, bear);
    act(&mut game, action);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(troll, CounterKind::PlusOne), 1);
    assert_eq!(game.object_view(bear).zone, Zone::Graveyard);

    ability(&mut game, trooper, 0);
    let action = discard(&game, giant);
    act(&mut game, action);
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert_eq!(game.object_view(trooper).power, 4);
    assert!(
        game.object_view(trooper)
            .keywords
            .contains(Keywords::TRAMPLE)
    );
    let extra = Action::AnnounceActivate {
        card: trooper,
        ability: 0,
        counter_payment: Counters::default(),
    };
    assert!(!game.legal_actions().contains(&extra));
    game.move_object(giant, Zone::Exile);

    begin_step(&mut game, Step::Upkeep);
    pass_pair(&mut game);
    let exile = Action::Sacrifice {
        object: game.object_ref(bear),
    };
    act(&mut game, exile);
    settle(&mut game);
    assert_eq!(game.object_view(bear).zone, Zone::Exile);
    assert_eq!(game.counter_count(troll, CounterKind::PlusOne), 2);
    begin_step(&mut game, Step::Upkeep);
    settle(&mut game);
    assert_eq!(game.object_view(troll).zone, Zone::Graveyard);
}

#[test]
fn glowspore_and_findbroker_offer_exact_graveyard_choices() {
    let mut game = scenario(P);
    let rival = put(&mut game, P.other(), "Forest", Zone::Graveyard);
    let own_land = put(&mut game, P, "Island", Zone::Library);
    let own_spell = put(&mut game, P, "Shock", Zone::Library);
    let own_creature = put(&mut game, P, "Bear Cub", Zone::Library);
    creature(&mut game, "Glowspore Shaman");
    pass_pair(&mut game);
    let menu = game.observe(P).effect_choice.unwrap();
    assert_eq!(menu.candidates, [game.object_ref(own_land)]);
    assert_eq!(game.object_view(own_spell).zone, Zone::Graveyard);
    select_object(&mut game, own_land);
    assert_eq!(game.top_library_card(P), Some(own_land));

    creature(&mut game, "Golgari Findbroker");
    for bad in [rival, own_spell] {
        assert!(!game.legal_actions().contains(&Action::ChooseTarget {
            target: Target::Card(bad)
        }));
    }
    target(&mut game, own_creature);
    finish_targets(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(own_creature).zone, Zone::Hand);
}

#[test]
fn izoni_counts_creature_cards_and_sacrifices_another_creature() {
    let mut game = scenario(P);
    put(&mut game, P, "Bear Cub", Zone::Graveyard);
    put(&mut game, P, "Hill Giant", Zone::Graveyard);
    put(&mut game, P, "Island", Zone::Graveyard);
    let izoni = creature(&mut game, "Izoni, Thousand-Eyed");
    settle(&mut game);
    assert_eq!(tokens(&game, 11679), 2);
    let token = game.controlled_token_ids(P).next().unwrap();
    ability(&mut game, izoni, 0);
    let self_sacrifice = Action::ChooseAdditionalCost {
        object: game.object_ref(izoni),
    };
    assert!(!game.legal_actions().contains(&self_sacrifice));
    let sacrifice = Action::ChooseAdditionalCost {
        object: game.object_ref(token),
    };
    act(&mut game, sacrifice);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(tokens(&game, 11679), 1);
    assert_eq!(game.object_view(izoni).zone, Zone::Battlefield);
    assert_eq!(game.state.players[P.index()].life, 21);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
}

#[test]
fn march_and_colossus_use_the_declared_x() {
    for name in ["March of the Multitudes", "Worldsoul Colossus"] {
        let mut game = scenario(P);
        let greens = put(&mut game, P, "Bear Cub", Zone::Battlefield);
        let whites = put(&mut game, P, "Savannah Lions", Zone::Battlefield);
        let spell = put(&mut game, P, name, Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: spell });
        act(&mut game, Action::ChooseX { value: 3 });
        act(&mut game, Action::BeginConvoke);
        convoke(&mut game, greens, ConvokeContribution::Green);
        convoke(&mut game, whites, ConvokeContribution::White);
        pay(&mut game);
        settle(&mut game);
        assert!(game.object_view(greens).tapped && game.object_view(whites).tapped);
        if name == "March of the Multitudes" {
            assert_eq!(tokens(&game, 6078), 3);
        } else {
            assert_eq!(game.counter_count(spell, CounterKind::PlusOne), 3);
        }
    }
}

#[test]
fn molderhulk_discounts_only_own_graveyard_creatures_and_returns_an_owned_land() {
    let mut game = scenario(P);
    for _ in 0..3 {
        put(&mut game, P, "Bear Cub", Zone::Graveyard);
    }
    put(&mut game, P.other(), "Hill Giant", Zone::Graveyard);
    put(&mut game, P, "Shock", Zone::Graveyard);
    let land = put(&mut game, P, "Forest", Zone::Graveyard);
    game.state.players[P.index()].mana = [0, 0, 1, 0, 1, 4];
    let hulk = creature(&mut game, "Molderhulk");
    target(&mut game, land);
    finish_targets(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].mana, [0; 6]);
    assert_eq!(game.object_view(land).zone, Zone::Battlefield);
    assert!(!game.object_view(land).tapped);
    assert_eq!(game.object_view(hulk).power, 6);
}

#[test]
fn ferox_loses_its_abilities_at_either_seats_request_and_replaces_opponent_discard() {
    for actor in [P, P.other()] {
        let mut game = scenario(P);
        let ferox = put(&mut game, P, "Nullhide Ferox", Zone::Battlefield);
        let opt = put(&mut game, P, "Opt", Zone::Hand);
        let can_opt = |game: &Game| {
            game.legal_actions().iter().any(|action| {
            matches!(action, Action::AnnounceCast { card } | Action::Cast { card, .. } if *card == opt)
        })
        };
        assert!(!can_opt(&game));
        assert!(
            game.object_view(ferox)
                .keywords
                .contains(Keywords::HEXPROOF)
        );
        game.state.priority = actor;
        activate(&mut game, ferox, 0, &[]);
        settle(&mut game);
        assert!(
            !game
                .object_view(ferox)
                .keywords
                .contains(Keywords::HEXPROOF)
        );
        assert!(can_opt(&game));
    }

    let mut game = scenario(P.other());
    let ferox = put(&mut game, P, "Nullhide Ferox", Zone::Hand);
    let nightmare = put(&mut game, P.other(), "Hopeless Nightmare", Zone::Hand);
    cast(&mut game, nightmare, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    act(&mut game, Action::Discard { card: ferox });
    settle(&mut game);
    assert_eq!(game.object_view(ferox).zone, Zone::Battlefield);
}

#[test]
fn assassin_requires_every_eligible_blocker() {
    let mut game = scenario(P);
    let assassin = put(&mut game, P, "Ochran Assassin", Zone::Battlefield);
    let first = put(&mut game, P.other(), "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
    let tapped = put(&mut game, P.other(), "Hill Giant", Zone::Battlefield);
    game.state.objects[tapped as usize].tapped = true;
    attack(&mut game, assassin);
    pass_pair(&mut game);
    assert!(!game.legal_actions().contains(&Action::FinishBlockers));
    act(
        &mut game,
        Action::Block {
            blocker: first,
            attacker: assassin,
        },
    );
    assert!(!game.legal_actions().contains(&Action::FinishBlockers));
    act(
        &mut game,
        Action::Block {
            blocker: second,
            attacker: assassin,
        },
    );
    assert!(game.legal_actions().contains(&Action::FinishBlockers));
    assert!(
        game.object_view(assassin)
            .keywords
            .contains(Keywords::DEATHTOUCH)
    );
}

#[test]
fn packs_favor_pumps_its_convoker_and_pause_only_prevents_combat() {
    let mut game = scenario(P);
    let friend = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let favor = put(&mut game, P, "Pack's Favor", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: favor });
    target(&mut game, friend);
    finish_targets(&mut game);
    act(&mut game, Action::BeginConvoke);
    convoke(&mut game, friend, ConvokeContribution::Green);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(friend).power, 5);
    assert!(game.object_view(friend).tapped);

    game.state.objects[friend as usize].tapped = false;
    let pause = put(&mut game, P, "Pause for Reflection", Zone::Hand);
    cast(&mut game, pause, None);
    settle(&mut game);
    attack(&mut game, friend);
    pass_pair(&mut game);
    act(&mut game, Action::FinishBlockers);
    pass_pair(&mut game);
    assert_eq!(game.state.players[P.other().index()].life, 20);
    let mountain = put(&mut game, P, "Mountain", Zone::Battlefield);
    let shock = put(&mut game, P, "Shock", Zone::Hand);
    game.state.priority = P;
    act(&mut game, Action::TapMana { card: mountain });
    cast(&mut game, shock, Some(Target::Player(P.other())));
    settle(&mut game);
    assert_eq!(game.state.players[P.other().index()].life, 18);
}

#[test]
fn pelt_collector_counts_greater_enters_and_deaths_and_gains_trample_at_three() {
    let mut game = scenario(P);
    let collector = put(&mut game, P, "Pelt Collector", Zone::Battlefield);
    creature(&mut game, "Grizzly Bears");
    settle(&mut game);
    assert_eq!(game.counter_count(collector, CounterKind::PlusOne), 1);
    let giant = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    game.move_object(giant, Zone::Graveyard);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.counter_count(collector, CounterKind::PlusOne), 2);
    assert!(
        !game
            .object_view(collector)
            .keywords
            .contains(Keywords::TRAMPLE)
    );
    creature(&mut game, "Colossal Dreadmaw");
    settle(&mut game);
    assert_eq!(game.counter_count(collector, CounterKind::PlusOne), 3);
    assert!(
        game.object_view(collector)
            .keywords
            .contains(Keywords::TRAMPLE)
    );
    game.pay_counters(collector, &Counters::of(CounterKind::PlusOne, 1));
    assert!(
        !game
            .object_view(collector)
            .keywords
            .contains(Keywords::TRAMPLE)
    );
}

#[test]
fn hatchery_and_sumala_expose_their_different_library_choices() {
    let mut game = scenario(P);
    let bear = put(&mut game, P, "Bear Cub", Zone::Library);
    let artifact = put(&mut game, P, "Springleaf Drum", Zone::Library);
    let enchantment = put(&mut game, P, "Urban Utopia", Zone::Library);
    let shock = put(&mut game, P, "Shock", Zone::Library);
    creature(&mut game, "Sumala Woodshaper");
    pass_pair(&mut game);
    let window = game.observe(P).library_selection.unwrap();
    assert_eq!(
        window.candidates,
        [game.object_ref(enchantment), game.object_ref(bear)]
    );
    assert!(game.observe(P.other()).library_selection.is_none());
    act(&mut game, Action::SelectLibrary { card: enchantment });
    act(&mut game, Action::FinishLibrarySelection);
    settle(&mut game);
    assert_eq!(game.object_view(enchantment).zone, Zone::Hand);
    for id in [bear, artifact, shock] {
        assert_eq!(game.object_view(id).zone, Zone::Library);
    }

    let mut game = scenario(P);
    put(&mut game, P, "Bear Cub", Zone::Graveyard);
    put(&mut game, P, "Hill Giant", Zone::Graveyard);
    let green = put(&mut game, P, "Grizzly Bears", Zone::Library);
    let nongreen = put(&mut game, P, "Savannah Lions", Zone::Library);
    let spider = creature(&mut game, "Hatchery Spider");
    assert_eq!(game.object_view(spider).zone, Zone::Stack);
    assert_eq!(
        game.observe(P).library_selection.unwrap().candidates,
        [game.object_ref(green)]
    );
    assert_eq!(
        game.observe(P.other())
            .library_selection
            .unwrap()
            .remaining
            .len(),
        2
    );
    act(&mut game, Action::SelectLibrary { card: green });
    act(&mut game, Action::FinishLibrarySelection);
    settle(&mut game);
    assert_eq!(game.object_view(green).zone, Zone::Battlefield);
    assert_eq!(game.object_view(nongreen).zone, Zone::Library);
    assert!(game.object_view(spider).keywords.contains(Keywords::REACH));
}

#[test]
fn swarm_guildmage_changes_combat_and_gains_life() {
    let mut game = scenario(P);
    let mage = put(&mut game, P, "Swarm Guildmage", Zone::Battlefield);
    let friend = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, P.other(), "Bear Cub", Zone::Battlefield);
    activate(&mut game, mage, 0, &[]);
    settle(&mut game);
    assert_eq!(
        (
            game.object_view(friend).power,
            game.object_view(friend).toughness
        ),
        (3, 2)
    );
    assert!(game.object_view(friend).keywords.contains(Keywords::MENACE));
    assert!(!game.object_view(enemy).keywords.contains(Keywords::MENACE));
    assert!(game.object_view(mage).tapped);
    game.state.objects[mage as usize].tapped = false;
    activate(&mut game, mage, 1, &[]);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 22);
}

#[test]
fn trostani_strengthens_other_creatures_and_restores_creature_owners() {
    let mut game = scenario(P);
    let other_creature = put(&mut game, P.other(), "Hill Giant", Zone::Battlefield);
    let our_creature = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let their_land = put(&mut game, P.other(), "Forest", Zone::Battlefield);
    game.record_fixed_control_batch([
        (game.object_ref(our_creature), P.other()),
        (game.object_ref(other_creature), P),
        (game.object_ref(their_land), P),
    ]);
    let trostani = creature(&mut game, "Trostani Discordant");
    settle(&mut game);
    assert_eq!(tokens(&game, 6078), 2);
    assert_eq!(game.object_view(trostani).power, 1);
    assert_eq!(game.object_view(other_creature).power, 4);
    begin_step(&mut game, Step::End);
    settle(&mut game);
    assert_eq!(game.object_view(our_creature).controller, P);
    assert_eq!(game.object_view(our_creature).power, 3);
    assert_eq!(game.object_view(other_creature).controller, P.other());
    assert_eq!(game.object_view(their_land).controller, P);
}

#[test]
fn underrealm_lich_replaces_draw_and_pays_life_without_a_tap_cost() {
    let mut game = scenario(P);
    let lich = put(&mut game, P, "Underrealm Lich", Zone::Battlefield);
    let forest = put(&mut game, P, "Forest", Zone::Library);
    let bears = put(&mut game, P, "Grizzly Bears", Zone::Library);
    let shock = put(&mut game, P, "Shock", Zone::Library);
    game.state.step = Step::Upkeep;
    pass_pair(&mut game);
    assert!(game.observe(P.other()).library_selection.is_none());
    act(&mut game, Action::SelectLibrary { card: bears });
    assert_eq!(game.object_view(bears).zone, Zone::Hand);
    for id in [forest, shock] {
        assert_eq!(game.object_view(id).zone, Zone::Graveyard);
    }
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 0);
    game.state.objects[lich as usize].tapped = true;
    activate(&mut game, lich, 0, &[]);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 16);
    assert!(game.object_view(lich).tapped);
    assert!(
        game.object_view(lich)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );
}

#[test]
fn bounty_can_choose_the_same_creature_in_separate_target_groups() {
    let mut game = scenario(P);
    let bear = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let giant = put(&mut game, P.other(), "Hill Giant", Zone::Battlefield);
    let bounty = put(&mut game, P, "Bounty of Might", Zone::Hand);
    announce(
        &mut game,
        bounty,
        &[Target::Card(bear), Target::Card(bear), Target::Card(giant)],
    );
    let checkpoint = game.snapshot();
    settle(&mut game);
    assert_eq!(game.object_view(bear).power, 8);
    assert_eq!(game.object_view(giant).power, 6);
    game.restore(&checkpoint).unwrap();
    game.move_object(giant, Zone::Exile);
    game.move_object(giant, Zone::Battlefield);
    settle(&mut game);
    assert_eq!(game.object_view(bear).power, 8);
    assert_eq!(game.object_view(giant).power, 3);
}

#[test]
fn prey_upon_and_uprising_keep_fight_groups_distinct() {
    for name in ["Prey Upon", "Undercity Uprising"] {
        let mut game = scenario(P);
        let own = put(&mut game, P, "Bear Cub", Zone::Battlefield);
        let second = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
        let enemy = put(&mut game, P.other(), "Hill Giant", Zone::Battlefield);
        let spell = put(&mut game, P, name, Zone::Hand);
        announce(&mut game, spell, &[Target::Card(own), Target::Card(enemy)]);
        let saved = game.snapshot();
        settle(&mut game);
        assert_eq!(game.object_view(own).zone, Zone::Graveyard);
        let sweep = name == "Undercity Uprising";
        assert_eq!(
            game.object_view(enemy).zone,
            if sweep {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
        assert_eq!(
            game.object_view(second)
                .keywords
                .contains(Keywords::DEATHTOUCH),
            sweep
        );

        game.restore(&saved).unwrap();
        game.move_object(enemy, Zone::Exile);
        settle(&mut game);
        assert_eq!(game.object_view(own).zone, Zone::Battlefield);
        assert_eq!(
            game.object_view(second)
                .keywords
                .contains(Keywords::DEATHTOUCH),
            sweep
        );
    }
}

#[test]
fn renewal_modes_make_a_vigilant_token_or_destroy_an_artifact() {
    for mode in [0, 1] {
        let mut game = scenario(P);
        let artifact = put(&mut game, P.other(), "Springleaf Drum", Zone::Battlefield);
        let helper = put(&mut game, P, "Bear Cub", Zone::Battlefield);
        let renewal = put(&mut game, P, "Sprouting Renewal", Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: renewal });
        act(&mut game, Action::ChooseMode { mode });
        if mode == 1 {
            target(&mut game, artifact);
        }
        finish_targets(&mut game);
        act(&mut game, Action::BeginConvoke);
        convoke(&mut game, helper, ConvokeContribution::Green);
        pay(&mut game);
        settle(&mut game);
        assert_eq!(tokens(&game, 11680), usize::from(mode == 0));
        assert_eq!(
            game.object_view(artifact).zone,
            if mode == 0 {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
        for id in game.controlled_token_ids(P) {
            assert!(game.object_view(id).keywords.contains(Keywords::VIGILANCE));
        }
    }
}

#[test]
fn knight_of_autumn_can_choose_all_three_entry_modes() {
    for mode in [0, 1, 2] {
        let mut game = scenario(P);
        let artifact = put(&mut game, P.other(), "Springleaf Drum", Zone::Battlefield);
        let knight = creature(&mut game, "Knight of Autumn");
        act(&mut game, Action::ChooseMode { mode });
        if mode == 1 {
            target(&mut game, artifact);
        }
        finish_targets(&mut game);
        settle(&mut game);
        assert_eq!(
            game.counter_count(knight, CounterKind::PlusOne),
            if mode == 0 { 2 } else { 0 }
        );
        assert_eq!(
            game.object_view(artifact).zone,
            if mode == 1 {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
        assert_eq!(
            game.state.players[P.index()].life,
            if mode == 2 { 24 } else { 20 }
        );
    }
}

#[test]
fn ledev_taps_untapped_creatures_for_growth_and_makes_a_soldier() {
    let mut game = scenario(P);
    let ledev = put(&mut game, P, "Ledev Champion", Zone::Battlefield);
    let helper = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    activate(&mut game, ledev, 0, &[]);
    settle(&mut game);
    assert_eq!(tokens(&game, 6078), 1);
    let soldier = game.controlled_token_ids(P).next().unwrap();
    attack(&mut game, ledev);
    pass_pair(&mut game);
    for card in [helper, soldier] {
        select_object(&mut game, card);
    }
    if game.legal_actions().contains(&Action::FinishEffectChoice) {
        act(&mut game, Action::FinishEffectChoice);
    }
    assert_eq!(game.object_view(ledev).power, 4);
    assert!(game.object_view(helper).tapped && game.object_view(soldier).tapped);
}

#[test]
fn harpooner_pumps_without_a_target_and_may_fight_a_flyer() {
    for fight in [None, Some(false), Some(true)] {
        let mut game = scenario(P);
        let flyer = put(
            &mut game,
            P.other(),
            "Warden of Evos Isle",
            Zone::Battlefield,
        );
        let ground = put(&mut game, P.other(), "Bear Cub", Zone::Battlefield);
        put(&mut game, P, "Grizzly Bears", Zone::Graveyard);
        let harpooner = creature(&mut game, "Kraul Harpooner");
        assert!(!game.legal_actions().contains(&Action::ChooseTarget {
            target: Target::Card(ground)
        }));
        if fight.is_some() {
            target(&mut game, flyer);
        }
        finish_targets(&mut game);
        pass_pair(&mut game);
        if let Some(accept) = fight {
            assert_eq!(game.object_view(harpooner).power, 4);
            act(&mut game, Action::ChooseOptional { accept });
        }
        settle(&mut game);
        assert_eq!(
            game.object_view(flyer).zone,
            if fight == Some(true) {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
        if fight != Some(true) {
            assert_eq!(game.object_view(harpooner).power, 4);
        }
    }

    let mut game = scenario(P);
    let flyer = put(
        &mut game,
        P.other(),
        "Warden of Evos Isle",
        Zone::Battlefield,
    );
    let shock = put(&mut game, P.other(), "Shock", Zone::Hand);
    put(&mut game, P, "Grizzly Bears", Zone::Graveyard);
    let harpooner = creature(&mut game, "Kraul Harpooner");
    target(&mut game, flyer);
    finish_targets(&mut game);
    act(&mut game, Action::Pass);
    cast(&mut game, shock, Some(Target::Card(harpooner)));
    pass_pair(&mut game);
    assert_eq!(game.object_view(harpooner).zone, Zone::Graveyard);
    assert_eq!(game.state.stack.len(), 1);
    pass_pair(&mut game);
    assert!(game.state.stack.is_empty());
    assert_eq!(game.state.pending, Pending::Priority);
    assert_eq!(game.object_view(flyer).zone, Zone::Battlefield);
    assert_eq!(game.object_view(flyer).damage, 0);
}

#[test]
fn vigorspore_grants_vigilance_and_undergrowth_but_only_one_blocker() {
    let mut game = scenario(P);
    put(&mut game, P, "Bear Cub", Zone::Graveyard);
    let other = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let blockers = [
        put(&mut game, P.other(), "Bear Cub", Zone::Battlefield),
        put(&mut game, P.other(), "Hill Giant", Zone::Battlefield),
    ];
    let wurm = creature(&mut game, "Vigorspore Wurm");
    target(&mut game, other);
    finish_targets(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(other).power, 3);
    assert!(
        game.object_view(other)
            .keywords
            .contains(Keywords::VIGILANCE)
    );
    game.state.objects[wurm as usize].summoning_sick = false;
    attack(&mut game, wurm);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::Block {
            blocker: blockers[0],
            attacker: wurm,
        },
    );
    assert!(!game.legal_actions().contains(&Action::Block {
        blocker: blockers[1],
        attacker: wurm
    }));
}

#[test]
fn urban_utopia_draws_and_grants_the_enchanted_lands_controller_mana() {
    let mut game = scenario(P);
    let land = put(&mut game, P.other(), "Forest", Zone::Battlefield);
    let aura = put(&mut game, P, "Urban Utopia", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(land)));
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
    assert_eq!(
        game.object_view(aura).attached_to,
        Some(game.object_ref(land))
    );
    game.state.priority = P.other();
    game.state.players[P.other().index()].mana = [0; 6];
    let red = [0, 0, 0, 1, 0, 0];
    choose(&mut game, |action| match action {
        Action::TapGrantedMana {
            card, production, ..
        }
        | Action::ActivateMana {
            card, production, ..
        } => *card == land && *production == red,
        _ => false,
    });
    assert_eq!(game.state.players[P.other().index()].mana, red);
    assert!(game.object_view(land).tapped);
}

#[test]
fn vivid_revival_returns_only_own_multicolored_cards_then_exiles_itself() {
    let mut game = scenario(P);
    let own = put(&mut game, P, "Golgari Findbroker", Zone::Graveyard);
    let other_own = put(&mut game, P, "Knight of Autumn", Zone::Graveyard);
    let monocolored = put(&mut game, P, "Bear Cub", Zone::Graveyard);
    let opponent = put(&mut game, P.other(), "Golgari Findbroker", Zone::Graveyard);
    let spell = put(&mut game, P, "Vivid Revival", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    for invalid in [monocolored, opponent] {
        assert!(!game.legal_actions().contains(&Action::ChooseTarget {
            target: Target::Card(invalid)
        }));
    }
    for card in [own, other_own] {
        target(&mut game, card);
    }
    finish_targets(&mut game);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(own).zone, Zone::Hand);
    assert_eq!(game.object_view(other_own).zone, Zone::Hand);
    assert_eq!(game.object_view(spell).zone, Zone::Exile);
}

#[test]
fn stoneglare_checks_toughness_and_can_retrieve_regal_gorgon() {
    let mut game = scenario(P);
    let victim = put(
        &mut game,
        P.other(),
        "Impervious Greatwurm",
        Zone::Battlefield,
    );
    let vraska = put(&mut game, P, "Vraska, Regal Gorgon", Zone::Graveyard);
    let spell = put(&mut game, P, "Vraska's Stoneglare", Zone::Hand);
    let library = game.state.players[P.index()].library.clone();
    cast(&mut game, spell, Some(Target::Card(victim)));
    pass_pair(&mut game);
    assert_eq!(game.state.players[P.index()].life, 36);
    assert_eq!(game.object_view(victim).zone, Zone::Battlefield);
    act(&mut game, Action::ChooseOptional { accept: true });
    act(
        &mut game,
        Action::ChooseSearchZones {
            library: false,
            graveyard: true,
        },
    );
    act(&mut game, Action::ChooseSearch { card: vraska });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    settle(&mut game);
    assert_eq!(game.object_view(vraska).zone, Zone::Hand);
    assert_eq!(game.state.players[P.index()].library, library);
}

#[test]
fn vraska_queen_sacrifices_another_permanent_destroys_and_creates_her_emblem() {
    let mut game = scenario(P);
    let queen = creature(&mut game, "Vraska, Golgari Queen");
    let land = put(&mut game, P, "Forest", Zone::Battlefield);
    let small = put(&mut game, P.other(), "Bear Cub", Zone::Battlefield);
    let big = put(&mut game, P.other(), "Hill Giant", Zone::Battlefield);
    let attacker = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let root = game.snapshot();
    activate(&mut game, queen, 0, &[]);
    pass_pair(&mut game);
    let land_action = Action::Sacrifice {
        object: game.object_ref(land),
    };
    let queen_action = Action::Sacrifice {
        object: game.object_ref(queen),
    };
    assert!(game.legal_actions().contains(&land_action));
    assert!(!game.legal_actions().contains(&queen_action));
    act(&mut game, land_action);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 21);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
    assert_eq!(game.counter_count(queen, CounterKind::Loyalty), 6);

    game.restore(&root).unwrap();
    ability(&mut game, queen, 1);
    assert!(!game.legal_actions().contains(&Action::ChooseTarget {
        target: Target::Card(big)
    }));
    target(&mut game, small);
    finish_targets(&mut game);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(small).zone, Zone::Graveyard);

    game.restore(&root).unwrap();
    game.move_object(small, Zone::Exile);
    game.move_object(big, Zone::Exile);
    game.add_counter(queen, CounterKind::Loyalty, 5);
    activate(&mut game, queen, 2, &[]);
    settle(&mut game);
    assert!(game.state.objects.iter().any(
        |object| object.zone == Zone::Command && object.card == Card::from_catalogue_id(11682)
    ));
    attack(&mut game, attacker);
    pass_pair(&mut game);
    act(&mut game, Action::FinishBlockers);
    pass_pair(&mut game);
    settle(&mut game);
    assert_eq!(game.outcome(), Some(Outcome::Winner(P)));
}

#[test]
fn regal_gorgon_and_attendant_apply_real_loyalty_and_death_rules() {
    let mut game = scenario(P);
    let gorgon = creature(&mut game, "Vraska, Regal Gorgon");
    let attendant = put(&mut game, P, "Attendant of Vraska", Zone::Battlefield);
    let other = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
    let initial = game.snapshot();
    activate(&mut game, gorgon, 0, &[attendant]);
    settle(&mut game);
    assert!(
        game.object_view(attendant)
            .keywords
            .contains(Keywords::MENACE)
    );
    assert_eq!(game.counter_count(attendant, CounterKind::PlusOne), 1);
    game.move_object(attendant, Zone::Graveyard);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 24);

    game.restore(&initial).unwrap();
    activate(&mut game, gorgon, 1, &[enemy]);
    settle(&mut game);
    assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);

    game.restore(&initial).unwrap();
    put(&mut game, P, "Bear Cub", Zone::Graveyard);
    put(&mut game, P, "Hill Giant", Zone::Graveyard);
    game.add_counter(gorgon, CounterKind::Loyalty, 5);
    activate(&mut game, gorgon, 2, &[]);
    settle(&mut game);
    for ally in [attendant, other] {
        assert_eq!(game.counter_count(ally, CounterKind::PlusOne), 2);
    }
    assert_eq!(game.counter_count(enemy, CounterKind::PlusOne), 0);
}

#[test]
fn assure_and_assemble_cast_with_their_own_costs_and_effects() {
    let mut game = scenario(P);
    let bear = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    game.state.players[P.index()].mana = [2, 0, 0, 0, 0, 0];
    cast_split(&mut game, "Assure // Assemble", SplitHalf::Left, &[bear]);
    settle(&mut game);
    assert_eq!(game.counter_count(bear, CounterKind::PlusOne), 1);
    assert!(
        game.object_view(bear)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );

    game.state.players[P.index()].mana = [1, 0, 0, 0, 1, 4];
    cast_split(&mut game, "Assure // Assemble", SplitHalf::Right, &[]);
    settle(&mut game);
    assert_eq!(tokens(&game, 11680), 3);
}

#[test]
fn find_returns_two_and_finality_optionally_raises_one_before_the_sweep() {
    let mut game = scenario(P);
    let bear = put(&mut game, P, "Bear Cub", Zone::Graveyard);
    let giant = put(&mut game, P, "Hill Giant", Zone::Graveyard);
    let noncreature = put(&mut game, P, "Forest", Zone::Graveyard);
    cast_split(
        &mut game,
        "Find // Finality",
        SplitHalf::Left,
        &[bear, giant],
    );
    settle(&mut game);
    for id in [bear, giant] {
        assert_eq!(game.object_view(id).zone, Zone::Hand);
    }
    assert_eq!(game.object_view(noncreature).zone, Zone::Graveyard);

    let ours = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut game, P.other(), "Hill Giant", Zone::Battlefield);
    game.state.objects[ours as usize].gained_keywords = Keywords::HEXPROOF;
    cast_split(&mut game, "Find // Finality", SplitHalf::Right, &[]);
    let start = game.snapshot();
    act(&mut game, Action::ChooseOptional { accept: false });
    settle(&mut game);
    assert_eq!(game.object_view(ours).zone, Zone::Graveyard);
    game.restore(&start).unwrap();
    select_object(&mut game, ours);
    settle(&mut game);
    assert_eq!(game.object_view(ours).toughness, 1);
    assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
}

#[test]
fn flower_gets_a_basic_plains_or_forest_and_flourish_pumps_only_yours() {
    let mut game = scenario(P);
    let plains = put(&mut game, P, "Plains", Zone::Library);
    let nonbasic = put(&mut game, P, "Temple Garden", Zone::Library);
    cast_split(&mut game, "Flower // Flourish", SplitHalf::Left, &[]);
    assert!(
        !game
            .legal_actions()
            .contains(&Action::ChooseSearch { card: nonbasic })
    );
    act(&mut game, Action::ChooseSearch { card: plains });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    settle(&mut game);
    assert_eq!(game.object_view(plains).zone, Zone::Hand);

    let own = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut game, P.other(), "Bear Cub", Zone::Battlefield);
    cast_split(&mut game, "Flower // Flourish", SplitHalf::Right, &[]);
    settle(&mut game);
    assert_eq!(game.object_view(own).power, 4);
    assert_eq!(game.object_view(foe).power, 2);
}

#[test]
fn status_changes_combat_and_statue_destroys_three_types() {
    for name in ["Bear Cub", "Springleaf Drum", "Rhythm of the Wild"] {
        let mut game = scenario(P);
        let bear = put(&mut game, P, "Bear Cub", Zone::Battlefield);
        let victim = put(&mut game, P.other(), name, Zone::Battlefield);
        cast_split(&mut game, "Status // Statue", SplitHalf::Left, &[bear]);
        settle(&mut game);
        let view = game.object_view(bear);
        assert_eq!((view.power, view.toughness), (3, 3));
        assert!(view.keywords.contains(Keywords::DEATHTOUCH));
        cast_split(&mut game, "Status // Statue", SplitHalf::Right, &[victim]);
        settle(&mut game);
        assert_eq!(game.object_view(victim).zone, Zone::Graveyard, "{name}");
    }
}
