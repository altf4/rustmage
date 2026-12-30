//! March of the Machine scenarios for collector numbers 217 through 337.

use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn start_activation(game: &mut Game, source: CardId, slot: u16) {
    choose(game, |action| {
        matches!(action, Action::AnnounceActivate { card, ability, .. }
            if *card == source && *ability == slot)
    });
}

fn activate(game: &mut Game, source: CardId, slot: u16, target: Option<Target>) {
    start_activation(game, source, slot);
    if let Some(target) = target {
        act(game, Action::ChooseTarget { target });
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn choose_cost_clause(game: &mut Game, kind: CastCostClause) {
    let clause = game
        .observe(game.actor().unwrap())
        .cast_costs
        .unwrap()
        .clauses
        .iter()
        .position(|row| row.clause == kind && !row.paid)
        .unwrap() as u16;
    act(game, Action::ChooseCastCost { clause });
}

fn treasure_count(game: &Game, player: Player) -> usize {
    game.controlled_token_ids(player)
        .filter(|&id| game.object_view(id).has_subtype("Treasure"))
        .count()
}

#[test]
fn wrenn_loyalty_and_land_mana_use_owned_receipts() {
    let player = Player::P0;
    let mut game = scenario(player);
    let wrenn = put(&mut game, player, "Wrenn and Realmbreaker", Zone::Hand);
    let land = put(&mut game, player, "Forest", Zone::Battlefield);
    let enemy = put(&mut game, player.other(), "Forest", Zone::Battlefield);
    cast(&mut game, wrenn, None);
    settle(&mut game);
    assert_eq!(game.counter_amounts(wrenn).get(CounterKind::Loyalty), 4);
    let snapshot = game.snapshot();

    start_activation(&mut game, wrenn, 0);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_amounts(wrenn).get(CounterKind::Loyalty), 5);
    assert_eq!(stats(&game, land), (3, 3));
    assert!(game.object_view(land).has_subtype("Elemental"));
    assert_ne!(game.object_view(land).kinds & 2, 0);
    let keywords = game.keywords(land);
    assert!(
        keywords.contains(
            Keywords::HEXPROOF
                .union(Keywords::VIGILANCE)
                .union(Keywords::HASTE)
        )
    );
    choose(&mut game, |action| {
        matches!(action,
        Action::TapGrantedMana { card, production, .. } | Action::AnnounceGrantedMana { card, production, .. }
            if *card == land && *production == [0, 1, 0, 0, 0, 0])
    });

    game.restore(&snapshot).unwrap();
    let nonpermanent = put(&mut game, player, "Shock", Zone::Library);
    let battle = put(&mut game, player, "@fixture/siege-front", Zone::Library);
    activate(&mut game, wrenn, 1, None);
    pass_pair(&mut game);
    let nonpermanent = game.object_ref(nonpermanent);
    let battle = game.object_ref(battle);
    reject(
        &mut game,
        Action::RecoverMilled {
            object: Some(nonpermanent),
        },
    );
    act(
        &mut game,
        Action::RecoverMilled {
            object: Some(battle),
        },
    );
    assert_eq!(game.object_view(battle.card).zone, Zone::Hand);
    assert_eq!(game.counter_amounts(wrenn).get(CounterKind::Loyalty), 2);

    game.restore(&snapshot).unwrap();
    game.add_counter(wrenn, CounterKind::Loyalty, 3);
    activate(&mut game, wrenn, 2, None);
    settle(&mut game);
    assert_eq!(game.object_view(wrenn).zone, Zone::Graveyard);
    let grave_land = put(&mut game, player, "Forest", Zone::Graveyard);
    act(&mut game, Action::PlayLand { card: grave_land });
    assert!(game.on_battlefield(grave_land));
    let grave_spell = put(&mut game, player, "Savannah Lions", Zone::Graveyard);
    act(&mut game, Action::AnnounceCast { card: grave_spell });
    pay(&mut game);
    settle(&mut game);
    assert!(game.on_battlefield(grave_spell));
}

#[test]
fn counter_observers_distinguish_first_recipient_and_printed_activation() {
    let p = Player::P0;
    let mut game = scenario(p);
    let brawler = put(&mut game, p, "Botanical Brawler", Zone::Hand);
    let artisan = put(&mut game, p, "Axgard Artisan", Zone::Battlefield);
    let recluse = put(&mut game, p, "Ruins Recluse", Zone::Battlefield);
    cast(&mut game, brawler, None);
    settle(&mut game);
    assert_eq!(stats(&game, brawler), (2, 2));
    assert!(game.keywords(brawler).contains(Keywords::TRAMPLE));
    assert!(
        game.keywords(recluse)
            .contains(Keywords::REACH.union(Keywords::DEATHTOUCH))
    );
    activate(&mut game, recluse, 0, None);
    settle(&mut game);
    assert_eq!(stats(&game, recluse), (2, 2));
    assert_eq!(stats(&game, brawler), (3, 3));
    let first = put(&mut game, p, "Snakeskin Veil", Zone::Hand);
    cast(&mut game, first, Some(Target::Card(artisan)));
    pass_pair(&mut game);
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    settle(&mut game);
    assert_eq!(stats(&game, brawler), (4, 4));
    assert_eq!(treasure_count(&game, p), 1);
    let second = put(&mut game, p, "Snakeskin Veil", Zone::Hand);
    cast(&mut game, second, Some(Target::Card(artisan)));
    settle(&mut game);
    assert_eq!(stats(&game, brawler), (4, 4));
    assert_eq!(treasure_count(&game, p), 1);
}

#[test]
fn drana_denies_enemy_activations_and_inherits_the_live_donor() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(opponent);
    let provider = put(&mut game, player, "Drana and Linvala", Zone::Battlefield);
    let elf = put(&mut game, opponent, "Llanowar Elves", Zone::Battlefield);
    let donor = put(&mut game, opponent, "Ruins Recluse", Zone::Battlefield);
    reject(&mut game, Action::TapMana { card: elf });
    let inherited = game.observe(player).inherited_abilities;
    let row = inherited
        .iter()
        .find(|row| row.donor.card == donor && row.source.card == provider)
        .unwrap();
    let (source, slot) = (row.source, row.slot);
    act(&mut game, Action::Pass);
    game.state.players[player.index()].mana = [0, 4, 0, 0, 0, 0];
    act(
        &mut game,
        Action::AnnounceInheritedAbility {
            source,
            slot,
            counter_payment: Counters::default(),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, provider), (4, 5));
    assert_eq!(stats(&game, donor), (1, 1));
    assert!(
        game.keywords(provider)
            .contains(Keywords::FLYING.union(Keywords::VIGILANCE))
    );
}

#[test]
fn top_cast_requires_a_matching_face_and_keeps_library_view_private() {
    let p = Player::P0;
    let mut game = scenario(p);
    let errant = put(&mut game, p, "Errant and Giada", Zone::Hand);
    cast(&mut game, errant, None);
    settle(&mut game);
    assert!(
        game.keywords(errant)
            .contains(Keywords::FLASH.union(Keywords::FLYING))
    );
    let ground = put(&mut game, p, "Savannah Lions", Zone::Library);
    let observer = game.observe(p);
    assert_eq!(
        observer.known_library_top[p.index()].unwrap().object.card,
        ground
    );
    assert!(game.observe(p.other()).known_library_top[p.index()].is_none());
    reject(&mut game, Action::AnnounceCast { card: ground });
    let flyer = put(&mut game, p, "Zephyr Winder", Zone::Library);
    cast(&mut game, flyer, None);
    assert_eq!(
        game.state.stack.last().unwrap().cast.unwrap().origin,
        Zone::Library
    );
    settle(&mut game);
    assert!(game.on_battlefield(flyer));
    assert_eq!(game.object_view(ground).zone, Zone::Library);
}

#[test]
fn mutagen_counts_exact_transformed_permanents_and_preserves_printed_keywords() {
    let p = Player::P1;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Mutagen Connoisseur", Zone::Hand);
    let incubator = put(&mut game, p, "@token/incubator", Zone::Battlefield);
    game.add_counter(incubator, CounterKind::PlusOne, 2);
    cast(&mut game, source, None);
    settle(&mut game);
    assert_eq!(stats(&game, source), (0, 5));
    activate(&mut game, incubator, 0, None);
    settle(&mut game);
    assert_eq!(stats(&game, source), (1, 5));
    assert!(
        game.keywords(source)
            .contains(Keywords::FLYING.union(Keywords::VIGILANCE))
    );
    game.record_control(game.object_ref(incubator), p.other(), None);
    assert_eq!(stats(&game, source), (0, 5));
}

#[test]
fn omnath_chooses_life_for_one_symbol_and_reveals_to_produce_mana() {
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Omnath, Locus of All", Zone::Hand);
    game.state.players[p.index()].mana = [1, 1, 0, 1, 1, 0];
    act(&mut game, Action::AnnounceCast { card: source });
    reject(&mut game, Action::ChooseSpellCost { cost: 0 });
    act(&mut game, Action::ChooseSpellCost { cost: 1 });
    act(&mut game, Action::BeginOrderedCosts);
    choose_cost_clause(&mut game, CastCostClause::Life(2));
    choose_cost_clause(&mut game, CastCostClause::Mana);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 18);
    assert!(game.on_battlefield(source));

    let top = put(&mut game, p, "Dragonclaw Strike", Zone::Library);
    game.begin_step(Step::Main1);
    game.prepare_triggers();
    pass_pair(&mut game);
    assert_eq!(
        game.observe(p).known_library_top[p.index()]
            .unwrap()
            .object
            .card,
        top
    );
    assert!(game.observe(p.other()).known_library_top[p.index()].is_none());
    act(&mut game, Action::ChooseOptional { accept: true });
    let production = [0, 1, 0, 1, 1, 0];
    act(&mut game, Action::ChooseMana { production });
    assert_eq!(game.state.players[p.index()].mana, production);
    assert_eq!(game.object_view(top).zone, Zone::Hand);
    pass_pair(&mut game);
    assert_eq!(game.state.players[p.index()].mana, [0, 0, 3, 0, 0, 0]);
}

#[test]
fn colorless_permanents_use_crew_equip_mana_and_sacrifice_normally() {
    let p = Player::P0;
    let mut game = scenario(p);
    let racer = put(&mut game, p, "Flywheel Racer", Zone::Battlefield);
    let kitesail = put(&mut game, p, "Kitesail", Zone::Battlefield);
    let crew = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let urn = put(&mut game, p, "Urn of Godfire", Zone::Battlefield);
    let target = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    assert!(!game.legal_actions().iter().any(|action| matches!(action,
        Action::ActivateMana { card, .. } | Action::AnnounceMana { card, .. } if *card == racer)));
    start_activation(&mut game, racer, 1);
    let object = game.object_ref(crew);
    act(&mut game, Action::ChooseCrewer { object });
    act(&mut game, Action::FinishCrew);
    settle(&mut game);
    assert_eq!(stats(&game, racer), (3, 2));
    assert!(game.keywords(racer).contains(Keywords::VIGILANCE));
    activate(&mut game, kitesail, 0, Some(Target::Card(racer)));
    settle(&mut game);
    assert_eq!(stats(&game, racer), (4, 2));
    assert!(game.keywords(racer).contains(Keywords::FLYING));

    for source in [racer, urn] {
        choose(&mut game, |action| {
            matches!(action,
            Action::ActivateMana { card, production, .. } | Action::AnnounceMana { card, production, .. }
                if *card == source && *production == [0, 0, 0, 1, 0, 0])
        });
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(&mut game);
        }
    }
    assert!(game.object_view(racer).tapped);
    assert!(!game.object_view(urn).tapped);
    activate(&mut game, urn, 1, Some(Target::Card(target)));
    settle(&mut game);
    assert_eq!(game.object_view(urn).zone, Zone::Graveyard);
    assert_eq!(game.object_view(target).zone, Zone::Graveyard);
}

#[test]
fn convoke_consumers_and_surveyor_apply_their_printed_entering_effects() {
    let p = Player::P0;
    let mut game = scenario(p);
    let hopper = put(&mut game, p, "Halo Hopper", Zone::Hand);
    let referee = put(&mut game, p, "Referee Squad", Zone::Hand);
    let surveyor = put(&mut game, p, "Skittering Surveyor", Zone::Hand);
    let other = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    let helpers =
        std::array::from_fn::<_, 3, _>(|_| put(&mut game, p, "Grizzly Bears", Zone::Battlefield));
    game.state.players[p.index()].mana = [0; 6];
    act(&mut game, Action::AnnounceCast { card: hopper });
    act(&mut game, Action::BeginConvoke);
    for card in helpers {
        let object = game.object_ref(card);
        act(
            &mut game,
            Action::ChooseConvoker {
                object,
                contribution: ConvokeContribution::Generic,
            },
        );
    }
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, hopper), (3, 2));
    assert_eq!(game.object_view(hopper).kinds & 17, 17);
    for creature in helpers {
        assert!(game.object_view(creature).tapped);
    }
    game.state.players[p.index()].mana = [0, 1, 0, 0, 0, 1];
    act(&mut game, Action::AnnounceCast { card: referee });
    act(&mut game, Action::BeginConvoke);
    let object = game.object_ref(hopper);
    act(
        &mut game,
        Action::ChooseConvoker {
            object,
            contribution: ConvokeContribution::Generic,
        },
    );
    pay(&mut game);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(hopper),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(other),
        },
    );
    settle(&mut game);
    assert!(game.object_view(other).tapped);
    assert_eq!(game.counter_amounts(other).get(CounterKind::Stun), 1);
    assert!(game.keywords(referee).contains(Keywords::VIGILANCE));

    game.state.players[p.index()].mana = [0, 0, 0, 0, 0, 3];
    let land = put(&mut game, p, "Island", Zone::Library);
    let wrong = put(&mut game, p, "Rogue's Passage", Zone::Library);
    cast(&mut game, surveyor, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    reject(&mut game, Action::ChooseSearch { card: wrong });
    act(&mut game, Action::ChooseSearch { card: land });
    if matches!(game.state.pending, Pending::EffectSearch { .. }) {
        act(&mut game, Action::FinishSearch);
    }
    settle(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Hand);
    assert!(
        game.observe(p.other())
            .known_hand
            .contains(&game.object_ref(land))
    );
}

#[test]
fn orthodoxy_counts_new_phyrexians_winder_untaps_and_yargle_keeps_its_base() {
    let p = Player::P0;
    let mut game = scenario(p);
    let essence = put(&mut game, p, "Essence of Orthodoxy", Zone::Hand);
    let second = put(&mut game, p, "Omnath, Locus of All", Zone::Hand);
    let winder = put(&mut game, p, "Zephyr Winder", Zone::Battlefield);
    let giant = put(&mut game, p, "Yargle and Multani", Zone::Hand);
    cast(&mut game, essence, None);
    settle(&mut game);
    let count_incubators = |g: &Game| {
        g.controlled_token_ids(p)
            .filter(|&id| {
                g.object_view(id).has_subtype("Incubator")
                    && g.counter_amounts(id).get(CounterKind::PlusOne) == 2
            })
            .count()
    };
    assert_eq!(count_incubators(&game), 1);
    act(&mut game, Action::AnnounceCast { card: second });
    act(&mut game, Action::ChooseSpellCost { cost: 0 });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(count_incubators(&game), 2);
    cast(&mut game, giant, None);
    settle(&mut game);
    assert_eq!(stats(&game, giant), (18, 6));
    assert!(game.object_view(giant).has_subtype("Frog"));
    assert_eq!(count_incubators(&game), 2);

    game.state.objects[giant as usize].tapped = true;
    game.apply_damage_batch(&[DamageEvent {
        source: game.damage_source(winder),
        target: Target::Player(p.other()),
        amount: 2,
        preventable: true,
        combat: true,
    }]);
    game.prepare_triggers();
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(giant),
        },
    );
    settle(&mut game);
    assert!(!game.object_view(giant).tapped);
    assert!(game.keywords(winder).contains(Keywords::FLYING));
}

fn choose_target(game: &mut Game, target: CardId) {
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
}

fn incubators(game: &Game, player: Player) -> Vec<CardId> {
    game.controlled_token_ids(player)
        .filter(|&id| game.object_view(id).has_subtype("Incubator"))
        .collect()
}

#[test]
fn incubate_providers_transform_live_tokens_and_apply_their_bonuses() {
    let p = Player::P0;
    let mut game = scenario(p);
    let sculpted = put(&mut game, p, "Sculpted Perfection", Zone::Hand);
    let vatkeeper = put(&mut game, p, "Elvish Vatkeeper", Zone::Hand);
    cast(&mut game, sculpted, None);
    settle(&mut game);
    let first = incubators(&game, p)[0];
    cast(&mut game, vatkeeper, None);
    settle(&mut game);
    assert_eq!(incubators(&game, p).len(), 2);
    assert_eq!(stats(&game, vatkeeper), (4, 4));
    activate(&mut game, vatkeeper, 0, Some(Target::Card(first)));
    settle(&mut game);
    assert_eq!(stats(&game, first), (5, 5));
    assert_eq!(game.counter_count(first, CounterKind::PlusOne), 4);
    assert!(game.object_view(first).has_subtype("Phyrexian"));

    let glissa = put(
        &mut game,
        p,
        "Glissa, Herald of Predation",
        Zone::Battlefield,
    );
    let second = incubators(&game, p)[0];
    game.begin_step(Step::BeginCombat);
    game.prepare_triggers();
    let mut double = game.clone();
    act(&mut double, Action::ChooseMode { mode: 0 });
    settle(&mut double);
    assert_eq!(incubators(&double, p).len(), 3);
    let mut transformed = game.clone();
    act(&mut transformed, Action::ChooseMode { mode: 1 });
    settle(&mut transformed);
    assert!(incubators(&transformed, p).is_empty());
    assert_eq!(stats(&transformed, second), (3, 3));
    act(&mut game, Action::ChooseMode { mode: 2 });
    settle(&mut game);
    let bonus = Keywords::FIRST_STRIKE.union(Keywords::DEATHTOUCH);
    assert!(game.keywords(glissa).contains(bonus));
    assert!(game.keywords(first).contains(bonus));
    assert!(!game.keywords(second).contains(bonus));
}

#[test]
fn seedpod_chooses_between_counter_placement_and_transforming() {
    let p = Player::P1;
    let mut game = scenario(p);
    let artifact = put(&mut game, p, "Swiftfoot Boots", Zone::Battlefield);
    game.create_tokens(p, Card::from_name("@token/incubator").unwrap(), 1, false);
    let token = incubators(&game, p)[0];
    game.add_counter(token, CounterKind::PlusOne, 2);
    let caretaker = put(&mut game, p, "Seedpod Caretaker", Zone::Hand);
    cast(&mut game, caretaker, None);
    pass_pair(&mut game);
    let mut counter = game.clone();
    act(&mut counter, Action::ChooseMode { mode: 0 });
    choose_target(&mut counter, artifact);
    settle(&mut counter);
    assert_eq!(counter.counter_count(artifact, CounterKind::PlusOne), 1);
    act(&mut game, Action::ChooseMode { mode: 1 });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(artifact),
        },
    );
    choose_target(&mut game, token);
    settle(&mut game);
    assert!(game.object_view(token).has_subtype("Phyrexian"));
    assert_eq!(game.counter_count(token, CounterKind::PlusOne), 2);
}

#[test]
fn marshal_rager_and_archivist_resolve_their_exact_selected_objects() {
    let p = Player::P0;
    let mut game = scenario(p);
    let marshal = put(&mut game, p, "Marshal of Zhalfir", Zone::Battlefield);
    game.create_tokens(
        p,
        Card::from_name("@token/mom-knight-vigilance").unwrap(),
        1,
        false,
    );
    let other_knight = game.controlled_token_ids(p).next().unwrap();
    let archivist = put(&mut game, p, "Phyrexian Archivist", Zone::Battlefield);
    let rager = put(&mut game, p, "Stormclaw Rager", Zone::Battlefield);
    let artifact = put(&mut game, p, "Swiftfoot Boots", Zone::Battlefield);
    assert_eq!(stats(&game, marshal), (2, 2));
    assert_eq!(stats(&game, other_knight), (3, 3));
    start_activation(&mut game, marshal, 0);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(marshal),
        },
    );
    choose_target(&mut game, archivist);
    pay(&mut game);
    settle(&mut game);
    assert!(game.object_view(archivist).tapped);

    start_activation(&mut game, rager, 0);
    let forbidden = game.object_ref(rager);
    reject(
        &mut game,
        Action::ChooseAdditionalCost { object: forbidden },
    );
    let object = game.object_ref(artifact);
    act(&mut game, Action::ChooseAdditionalCost { object });
    if matches!(game.state.pending, Pending::CastCosts { .. }) {
        choose_cost_clause(&mut game, CastCostClause::Mana);
    }
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, rager), (3, 3));
    assert_eq!(game.object_view(artifact).zone, Zone::Graveyard);
    assert_eq!(game.hand_count(p), 1);

    game.state.objects[archivist as usize].tapped = false;
    let enemy_card = put(&mut game, p.other(), "Shock", Zone::Graveyard);
    activate(&mut game, archivist, 0, Some(Target::Card(enemy_card)));
    settle(&mut game);
    assert_eq!(
        game.state.players[p.other().index()].library.first(),
        Some(&enemy_card)
    );
}

#[test]
fn hoplite_copies_yeti_backup_without_moving_the_original_grant() {
    let p = Player::P0;
    let mut game = scenario(p);
    let hoplite = put(&mut game, p, "Mirror-Shield Hoplite", Zone::Battlefield);
    let first = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let yeti = put(&mut game, p, "Cragsmasher Yeti", Zone::Hand);
    cast(&mut game, yeti, None);
    pass_pair(&mut game);
    choose_target(&mut game, first);
    assert_eq!(game.state.stack.len(), 2);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::SetStackTarget {
            index: 0,
            target: Target::Card(hoplite),
        },
    );
    act(&mut game, Action::FinishStackTargets);
    settle(&mut game);
    for target in [hoplite, first] {
        assert_eq!(stats(&game, target), (4, 4));
        assert!(game.keywords(target).contains(Keywords::TRAMPLE));
    }
    assert!(game.keywords(yeti).contains(Keywords::TRAMPLE));

    let cycling = put(&mut game, p, "Cragsmasher Yeti", Zone::Hand);
    let mountain = put(&mut game, p, "Mountain", Zone::Library);
    activate(&mut game, cycling, 0, None);
    pass_pair(&mut game);
    act(&mut game, Action::ChooseSearch { card: mountain });
    act(&mut game, Action::FinishSearch);
    assert_eq!(game.object_view(mountain).zone, Zone::Hand);
    assert_eq!(game.object_view(cycling).zone, Zone::Graveyard);
}

#[test]
fn stormsculptor_recognizes_unassisted_convoke_casts_and_protected_battles() {
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Joyful Stormsculptor", Zone::Hand);
    let hopper = put(&mut game, p, "Halo Hopper", Zone::Hand);
    let battle = put(&mut game, p, "@fixture/siege-front", Zone::Battlefield);
    game.set_battle_protector(game.object_ref(battle), p.other());
    game.add_counter(battle, CounterKind::Defense, 2);
    cast(&mut game, source, None);
    settle(&mut game);
    assert_eq!(game.controlled_token_ids(p).count(), 2);
    cast(&mut game, hopper, None);
    settle(&mut game);
    assert_eq!(game.state.players[p.other().index()].life, 19);
    assert_eq!(game.counter_count(battle, CounterKind::Defense), 1);
}

#[test]
fn surrak_grants_only_nontoken_entrants_growth_and_trumpeter_uses_turn_history() {
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Surrak and Goreclaw", Zone::Battlefield);
    let trumpeter = put(&mut game, p, "Fairgrounds Trumpeter", Zone::Hand);
    let newcomer = put(&mut game, p, "Grizzly Bears", Zone::Hand);
    cast(&mut game, trumpeter, None);
    settle(&mut game);
    assert_eq!(stats(&game, source), (6, 5));
    assert_eq!(stats(&game, trumpeter), (3, 3));
    cast(&mut game, newcomer, None);
    settle(&mut game);
    assert_eq!(stats(&game, newcomer), (3, 3));
    assert!(
        game.keywords(newcomer)
            .contains(Keywords::HASTE.union(Keywords::TRAMPLE))
    );
    game.create_tokens(
        p,
        Card::from_name("@token/mom-elemental-blue-red").unwrap(),
        1,
        false,
    );
    settle(&mut game);
    let token = game.controlled_token_ids(p).next().unwrap();
    assert_eq!(stats(&game, token), (1, 1));
    assert!(!game.keywords(token).contains(Keywords::HASTE));
    game.begin_step(Step::End);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(stats(&game, trumpeter), (4, 4));
}

fn combat_hit(game: &mut Game, dealer: CardId, player: Player) {
    game.apply_damage_batch(&[DamageEvent {
        source: game.damage_source(dealer),
        target: Target::Player(player),
        amount: 2,
        preventable: true,
        combat: true,
    }]);
    game.prepare_triggers();
}

#[test]
fn sword_protects_its_bearer_and_casts_the_card_just_surveilled() {
    let p = Player::P0;
    let mut game = scenario(p);
    let sword = put(&mut game, p, "Sword of Once and Future", Zone::Battlefield);
    let bearer = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let top = put(&mut game, p, "Shock", Zone::Library);
    let underneath = put(&mut game, p, "Forest", Zone::Library);
    activate(&mut game, sword, 0, Some(Target::Card(bearer)));
    settle(&mut game);
    assert_eq!(stats(&game, bearer), (4, 4));
    assert!(
        game.keywords(bearer)
            .contains(Keywords::PROTECTION_BLUE.union(Keywords::PROTECTION_BLACK))
    );
    combat_hit(&mut game, bearer, p.other());
    pass_pair(&mut game);
    assert!(game.observe(p).library_choice.unwrap().surveil);
    act(
        &mut game,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Graveyard,
        },
    );
    act(
        &mut game,
        Action::ArrangeLibrary {
            card: underneath,
            destination: LibraryDestination::Top,
        },
    );
    assert_eq!(game.object_view(top).zone, Zone::Graveyard);
    for viewer in [p, p.other()] {
        let offer = game.observe(viewer).resolution_free_casts.unwrap();
        assert_eq!(offer.origin, Zone::Graveyard);
        assert_eq!(offer.spell_kinds, 4 | 8);
        assert_eq!(offer.casts_remaining, Some(1));
        assert!(offer.paid.is_none());
        assert!(offer.exile_on_graveyard);
    }
    let object = game.object_ref(top);
    act(
        &mut game,
        Action::CastExiledDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    if game
        .legal_actions()
        .contains(&Action::FinishResolutionCasts)
    {
        act(&mut game, Action::FinishResolutionCasts);
    }
    settle(&mut game);
    assert_eq!(game.state.players[p.other().index()].life, 16);
    assert_eq!(game.object_view(top).zone, Zone::Exile);
}

fn open_attack(game: &mut Game, attackers: &[CardId]) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for &card in attackers {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
}

#[test]
fn pegasus_targets_only_another_ground_attacker_and_terror_pays_before_targeting() {
    let p = Player::P0;
    let mut game = scenario(p);
    let pegasus = put(&mut game, p, "Phyrexian Pegasus", Zone::Battlefield);
    let ground = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let back = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    open_attack(&mut game, &[pegasus, ground]);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(back),
        },
    );
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(pegasus),
        },
    );
    choose_target(&mut game, ground);
    settle(&mut game);
    assert!(game.keywords(ground).contains(Keywords::FLYING));
    assert!(!game.keywords(back).contains(Keywords::FLYING));

    let mut game = scenario(p);
    let terror = put(&mut game, p, "Terror of Towashi", Zone::Battlefield);
    let creature = put(&mut game, p, "Grizzly Bears", Zone::Graveyard);
    let enemy = put(&mut game, p.other(), "Grizzly Bears", Zone::Graveyard);
    open_attack(&mut game, &[terror]);
    assert!(game.state.stack.last().unwrap().targets.is_empty());
    pass_pair(&mut game);
    let mut declined = game.clone();
    act(&mut declined, Action::DeclineResolutionMana);
    assert_eq!(declined.object_view(creature).zone, Zone::Graveyard);
    choose(&mut game, |action| {
        matches!(action, Action::PayResolutionMana { .. })
    });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    choose_target(&mut game, creature);
    settle(&mut game);
    let view = game.object_view(creature);
    assert_eq!(view.zone, Zone::Battlefield);
    assert!(view.has_subtype("Bear") && view.has_subtype("Phyrexian"));
}

#[test]
fn seer_observes_one_simultaneous_departure_while_crocodile_incubates() {
    let p = Player::P0;
    let mut game = scenario(p);
    let seer = put(&mut game, p, "Seer of Stolen Sight", Zone::Battlefield);
    let croc = put(&mut game, p, "Injector Crocodile", Zone::Battlefield);
    let shock = put(&mut game, p, "Shock", Zone::Library);
    let attacker = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    game.apply_damage_batch(&[seer, croc].map(|card| DamageEvent {
        source: game.damage_source(attacker),
        target: Target::Card(card),
        amount: 5,
        preventable: true,
        combat: false,
    }));
    game.state_based_actions();
    game.prepare_triggers();
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    assert_eq!(game.state.stack.len(), 2);
    for _ in 0..4 {
        match game.state.pending {
            Pending::EffectLibrary { .. } => {
                act(
                    &mut game,
                    Action::ArrangeLibrary {
                        card: shock,
                        destination: LibraryDestination::Graveyard,
                    },
                );
                break;
            }
            Pending::Priority => pass_pair(&mut game),
            pending => panic!("unexpected departure continuation {pending:?}"),
        }
    }
    settle(&mut game);
    assert_eq!(game.object_view(shock).zone, Zone::Graveyard);
    let token = incubators(&game, p)[0];
    assert_eq!(game.counter_count(token, CounterKind::PlusOne), 3);

    let hand = put(&mut game, p, "Injector Crocodile", Zone::Hand);
    let swamp = put(&mut game, p, "Swamp", Zone::Library);
    activate(&mut game, hand, 0, None);
    pass_pair(&mut game);
    act(&mut game, Action::ChooseSearch { card: swamp });
    if matches!(game.state.pending, Pending::EffectSearch { .. }) {
        act(&mut game, Action::FinishSearch);
    }
    assert_eq!(game.object_view(swamp).zone, Zone::Hand);
    assert_eq!(incubators(&game, p), [token]);
}

#[test]
fn mascot_keeps_its_four_card_choice_private_and_has_ward_three() {
    let p = Player::P0;
    let mut game = scenario(p);
    let mascot = put(&mut game, p, "Interdisciplinary Mascot", Zone::Hand);
    let cards = ["Forest", "Mountain", "Island", "Swamp"]
        .map(|name| put(&mut game, p, name, Zone::Library));
    cast(&mut game, mascot, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    assert_eq!(
        game.observe(p).library_selection.unwrap().remaining.len(),
        4
    );
    assert!(game.observe(p.other()).library_selection.is_none());
    act(&mut game, Action::SelectLibrary { card: cards[1] });
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut game, Action::FinishLibrarySelection);
    }
    settle(&mut game);
    assert_eq!(game.object_view(cards[1]).zone, Zone::Hand);
    act(&mut game, Action::Pass);
    let removal = put(&mut game, p.other(), "Murder", Zone::Hand);
    cast(&mut game, removal, Some(Target::Card(mascot)));
    pass_pair(&mut game);
    assert!(game.legal_actions().iter().any(|action| matches!(action, Action::PayResolutionMana { payment } if payment.iter().sum::<u32>() == 3)));
    act(&mut game, Action::DeclineResolutionMana);
    settle(&mut game);
    assert!(game.on_battlefield(mascot));
}

fn cast_siege(game: &mut Game, player: Player, name: &str) -> CardId {
    let battle = put(game, player, name, Zone::Hand);
    cast(game, battle, None);
    pass_pair(game);
    assert_eq!(
        game.object_view(battle).battle_protector,
        Some(player.other())
    );
    battle
}

fn announce_transformed(game: &mut Game, battle: CardId) {
    let player = game.state.active;
    let dealer = put(game, player, "Hill Giant", Zone::Battlefield);
    game.apply_damage_batch(&[DamageEvent {
        source: game.damage_source(dealer),
        target: Target::Card(battle),
        amount: i128::from(game.counter_count(battle, CounterKind::Defense)),
        preventable: true,
        combat: false,
    }]);
    game.prepare_triggers();
    assert_eq!(
        game.state.stack.last().unwrap().kind,
        StackKind::SiegeDefeat
    );
    pass_pair(game);
    let object = game.object_ref(battle);
    act(
        game,
        Action::CastExiledDuringResolution {
            object,
            face: CastFace::Back,
        },
    );
}

fn pay_transformed(game: &mut Game) {
    pay(game);
    if matches!(game.state.pending, Pending::ResolutionCasts { .. }) {
        act(game, Action::FinishResolutionCasts);
    }
}

#[test]
fn amonkhet_mills_and_reuses_the_exact_opposing_graveyard_creature() {
    let p = Player::P0;
    let mut game = scenario(p);
    let donor = put(&mut game, p.other(), "Grizzly Bears", Zone::Library);
    let discard = put(&mut game, p.other(), "Shock", Zone::Hand);
    let battle = cast_siege(&mut game, p, "Invasion of Amonkhet // Lazotep Convert");
    pass_pair(&mut game);
    act(&mut game, Action::Discard { card: discard });
    settle(&mut game);
    assert_eq!(game.object_view(donor).zone, Zone::Graveyard);
    assert_eq!(game.hand_count(p), 1);
    assert_eq!(game.state.players[p.other().index()].library.len(), 6);
    announce_transformed(&mut game, battle);
    pay_transformed(&mut game);
    pass_pair(&mut game);
    let object = game.object_ref(donor);
    act(
        &mut game,
        Action::ChooseEntryCopy {
            object: Some(object),
        },
    );
    assert_eq!(stats(&game, battle), (4, 4));
    let copy = game.object_view(battle);
    assert!(copy.has_subtype("Zombie") && copy.has_subtype("Bear"));
    assert_eq!(copy.colors, 4 | 16);
    assert_eq!(game.object_ref(donor), object);
}

#[test]
fn ashen_reaper_checks_the_graveyard_event_on_resolution() {
    let p = Player::P0;
    let mut game = scenario(p);
    let reaper = cast_siege(&mut game, p, "Invasion of Azgol // Ashen Reaper");
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    settle(&mut game);
    announce_transformed(&mut game, reaper);
    pay_transformed(&mut game);
    settle(&mut game);
    let artifact = put(&mut game, p.other(), "Ornithopter", Zone::Battlefield);
    let spell = put(&mut game, p, "Disenchant", Zone::Hand);
    game.begin_step(Step::End);
    game.give_priority();
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 1);

    let mut no_departure = game.clone();
    settle(&mut no_departure);
    assert_eq!(stats(&no_departure, reaper), (2, 1));

    cast(&mut game, spell, Some(Target::Card(artifact)));
    settle(&mut game);
    assert_eq!(game.object_view(artifact).zone, Zone::Graveyard);
    assert_eq!(game.counter_count(reaper, CounterKind::PlusOne), 1);
    assert_eq!(stats(&game, reaper), (3, 2));
}

#[test]
fn azgol_and_moag_use_live_sacrifices_and_controller_relative_counters() {
    let p = Player::P0;
    let mut game = scenario(p);
    let victim = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    let azgol = cast_siege(&mut game, p, "Invasion of Azgol // Ashen Reaper");
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    pass_pair(&mut game);
    let object = game.object_ref(victim);
    act(&mut game, Action::Sacrifice { object });
    settle(&mut game);
    assert_eq!(game.state.players[p.other().index()].life, 19);
    announce_transformed(&mut game, azgol);
    pay_transformed(&mut game);
    settle(&mut game);
    assert!(game.keywords(azgol).contains(Keywords::MENACE));

    let controlled = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    let own = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    game.record_control(game.object_ref(controlled), p, None);
    game.record_control(game.object_ref(own), p.other(), None);
    let moag = cast_siege(&mut game, p, "Invasion of Moag // Bloomwielder Dryads");
    settle(&mut game);
    assert_eq!(game.counter_count(controlled, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(own, CounterKind::PlusOne), 0);
    announce_transformed(&mut game, moag);
    pay_transformed(&mut game);
    settle(&mut game);
    game.begin_step(Step::End);
    game.prepare_triggers();
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    choose_target(&mut game, controlled);
    settle(&mut game);
    assert_eq!(stats(&game, azgol), (4, 3));
    assert_eq!(game.counter_count(controlled, CounterKind::PlusOne), 2);
    assert_eq!(stats(&game, moag), (3, 3));
}

#[test]
fn ergamon_exchanges_a_discard_and_the_back_can_find_a_battle() {
    let p = Player::P0;
    let mut game = scenario(p);
    let first = put(&mut game, p, "Shock", Zone::Hand);
    let replacement = put(&mut game, p, "Island", Zone::Library);
    let ergamon = cast_siege(&mut game, p, "Invasion of Ergamon // Truga Cliffcharger");
    pass_pair(&mut game);
    act(&mut game, Action::Discard { card: first });
    settle(&mut game);
    assert_eq!(treasure_count(&game, p), 1);
    assert_eq!(game.object_view(replacement).zone, Zone::Hand);
    announce_transformed(&mut game, ergamon);
    pay_transformed(&mut game);
    pass_pair(&mut game);
    pass_pair(&mut game);
    act(&mut game, Action::Discard { card: replacement });
    let battle = put(&mut game, p, "@fixture/siege-front", Zone::Library);
    act(&mut game, Action::ChooseSearch { card: battle });
    if matches!(game.state.pending, Pending::EffectSearch { .. }) {
        act(&mut game, Action::FinishSearch);
    }
    assert_eq!(game.object_view(battle).zone, Zone::Hand);
    assert!(game.keywords(ergamon).contains(Keywords::TRAMPLE));
}

#[test]
fn kaladesh_kylem_and_xerex_resolve_both_physical_faces() {
    let p = Player::P0;
    let mut game = scenario(p);
    let kaladesh = cast_siege(
        &mut game,
        p,
        "Invasion of Kaladesh // Aetherwing, Golden-Scale Flagship",
    );
    settle(&mut game);
    let thopter = game.controlled_token_ids(p).next().unwrap();
    assert_eq!(stats(&game, thopter), (1, 1));
    assert!(game.keywords(thopter).contains(Keywords::FLYING));
    announce_transformed(&mut game, kaladesh);
    pay_transformed(&mut game);
    settle(&mut game);
    start_activation(&mut game, kaladesh, 0);
    let object = game.object_ref(thopter);
    act(&mut game, Action::ChooseCrewer { object });
    act(&mut game, Action::FinishCrew);
    settle(&mut game);
    assert_eq!(stats(&game, kaladesh), (2, 4));

    let kylem = cast_siege(&mut game, p, "Invasion of Kylem // Valor's Reach Tag Team");
    choose_target(&mut game, thopter);
    act(&mut game, Action::FinishTargets);
    settle(&mut game);
    assert_eq!(stats(&game, thopter), (3, 1));
    assert!(
        game.keywords(thopter)
            .contains(Keywords::VIGILANCE.union(Keywords::HASTE))
    );
    announce_transformed(&mut game, kylem);
    pay_transformed(&mut game);
    settle(&mut game);
    let warriors = game
        .controlled_token_ids(p)
        .filter(|&id| game.object_view(id).has_subtype("Warrior"))
        .collect::<Vec<_>>();
    assert_eq!(warriors.len(), 2);
    assert!(warriors.iter().all(|&id| stats(&game, id) == (3, 2)));

    let enemy = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    let xerex = cast_siege(&mut game, p, "Invasion of Xerex // Vertex Paladin");
    choose_target(&mut game, enemy);
    settle(&mut game);
    assert_eq!(game.object_view(enemy).zone, Zone::Hand);
    announce_transformed(&mut game, xerex);
    pay_transformed(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, xerex), (8, 8));
    assert!(game.keywords(xerex).contains(Keywords::FLYING));
}

#[test]
fn lorwyn_and_tolvada_filter_live_power_and_nonbattle_permanent_kinds() {
    let p = Player::P0;
    let mut game = scenario(p);
    for _ in 0..2 {
        put(&mut game, p, "Forest", Zone::Battlefield);
    }
    let elf = put(&mut game, p.other(), "Llanowar Elves", Zone::Battlefield);
    let large = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let valid = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    let lorwyn = cast_siege(&mut game, p, "Invasion of Lorwyn // Winnowing Forces");
    for invalid in [elf, large] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(invalid),
            },
        );
    }
    choose_target(&mut game, valid);
    settle(&mut game);
    assert_eq!(game.object_view(valid).zone, Zone::Graveyard);
    announce_transformed(&mut game, lorwyn);
    pay_transformed(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, lorwyn), (2, 2));

    let land = put(&mut game, p, "Forest", Zone::Graveyard);
    let rejected_battle = put(&mut game, p, "@fixture/siege-front", Zone::Graveyard);
    let tolvada = cast_siege(&mut game, p, "Invasion of Tolvada // The Broken Sky");
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(rejected_battle),
        },
    );
    choose_target(&mut game, land);
    settle(&mut game);
    assert!(game.on_battlefield(land));
    assert_eq!(stats(&game, lorwyn), (3, 3));
    announce_transformed(&mut game, tolvada);
    pay_transformed(&mut game);
    settle(&mut game);
    game.begin_step(Step::End);
    game.prepare_triggers();
    settle(&mut game);
    let spirit = game
        .controlled_token_ids(p)
        .find(|&id| game.object_view(id).has_subtype("Spirit"))
        .unwrap();
    assert_eq!(stats(&game, spirit), (2, 1));
    assert!(
        game.keywords(spirit)
            .contains(Keywords::FLYING.union(Keywords::LIFELINK))
    );
}

#[test]
fn capenna_queues_a_separate_exile_and_cannon_uses_live_shared_types() {
    let p = Player::P0;
    let mut game = scenario(p);
    let fodder = put(&mut game, p, "Swiftfoot Boots", Zone::Battlefield);
    let recipient = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    let unrelated = put(&mut game, p, "Savannah Lions", Zone::Battlefield);
    let capenna = cast_siege(
        &mut game,
        p,
        "Invasion of New Capenna // Holy Frazzle-Cannon",
    );
    assert!(game.state.stack.last().unwrap().targets.is_empty());
    pass_pair(&mut game);
    let object = game.object_ref(fodder);
    act(&mut game, Action::Sacrifice { object });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(recipient),
        },
    );
    choose_target(&mut game, enemy);
    settle(&mut game);
    assert_eq!(game.object_view(enemy).zone, Zone::Exile);
    announce_transformed(&mut game, capenna);
    pay_transformed(&mut game);
    settle(&mut game);
    activate(&mut game, capenna, 0, Some(Target::Card(recipient)));
    settle(&mut game);
    open_attack(&mut game, &[recipient]);
    settle(&mut game);
    assert_eq!(game.counter_count(recipient, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(other, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(unrelated, CounterKind::PlusOne), 0);
}

#[test]
fn new_phyrexia_retains_x_and_teferi_taps_only_at_resolution() {
    let p = Player::P0;
    let mut game = scenario(p);
    let target = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    let expensive = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let battle = put(
        &mut game,
        p,
        "Invasion of New Phyrexia // Teferi Akosa of Zhalfir",
        Zone::Hand,
    );
    act(&mut game, Action::AnnounceCast { card: battle });
    act(&mut game, Action::ChooseX { value: 2 });
    pay(&mut game);
    settle(&mut game);
    let knights = game.controlled_token_ids(p).collect::<Vec<_>>();
    assert_eq!(knights.len(), 2);
    assert!(
        knights.iter().all(
            |&id| stats(&game, id) == (2, 2) && game.keywords(id).contains(Keywords::VIGILANCE)
        )
    );
    announce_transformed(&mut game, battle);
    pay_transformed(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(battle, CounterKind::Loyalty), 4);

    let mut plus = game.clone();
    let creature = put(&mut plus, p, "Bear Cub", Zone::Library);
    let other = put(&mut plus, p, "Darksteel Citadel", Zone::Library);
    activate(&mut plus, battle, 0, None);
    pass_pair(&mut plus);
    assert_eq!(plus.hand_count(p), 2);
    assert!(plus.observe(p.other()).effect_choice.is_none());
    reject(&mut plus, Action::Discard { card: other });
    act(&mut plus, Action::Discard { card: creature });
    assert_eq!(plus.object_view(creature).zone, Zone::Graveyard);
    assert_eq!(plus.object_view(other).zone, Zone::Hand);

    activate(&mut game, battle, 2, None);
    assert!(game.state.stack.last().unwrap().targets.is_empty());
    assert!(knights.iter().all(|&id| !game.object_view(id).tapped));
    pass_pair(&mut game);
    for id in knights {
        let object = game.object_ref(id);
        act(&mut game, Action::ChooseEffectObject { object });
    }
    act(&mut game, Action::FinishEffectChoice);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(expensive),
        },
    );
    choose_target(&mut game, target);
    settle(&mut game);
    assert_eq!(game.object_view(target).zone, Zone::Library);
}

#[test]
fn pyrulea_draws_the_revealed_double_face_and_grants_trample_to_transformed_peers() {
    let p = Player::P0;
    let mut game = scenario(p);
    let peer = put(&mut game, p, "@token/incubator", Zone::Battlefield);
    game.add_counter(peer, CounterKind::PlusOne, 1);
    activate(&mut game, peer, 0, None);
    settle(&mut game);
    let double = put(
        &mut game,
        p,
        "Invasion of Xerex // Vertex Paladin",
        Zone::Library,
    );
    let ordinary = put(&mut game, p, "Grizzly Bears", Zone::Library);
    let land = put(&mut game, p, "Forest", Zone::Library);
    let pyrulea = cast_siege(&mut game, p, "Invasion of Pyrulea // Gargantuan Slabhorn");
    pass_pair(&mut game);
    for card in [ordinary, land] {
        act(
            &mut game,
            Action::ArrangeLibrary {
                card,
                destination: LibraryDestination::Bottom,
            },
        );
    }
    act(
        &mut game,
        Action::ArrangeLibrary {
            card: double,
            destination: LibraryDestination::Top,
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(double).zone, Zone::Hand);
    assert!(
        game.observe(p.other())
            .known_hand
            .contains(&game.object_ref(double))
    );
    announce_transformed(&mut game, pyrulea);
    pay_transformed(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, pyrulea), (4, 4));
    assert!(game.keywords(peer).contains(Keywords::TRAMPLE));
}

#[test]
fn alara_leaves_an_unselected_hit_exiled_and_the_back_resolves_both_target_groups() {
    let p = Player::P0;
    let mut game = scenario(p);
    let copied = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let target = put(&mut game, p.other(), "Swiftfoot Boots", Zone::Battlefield);
    let artifact = put(&mut game, p, "Swiftfoot Boots", Zone::Hand);
    let first = put(&mut game, p, "Grizzly Bears", Zone::Library);
    let second = put(&mut game, p, "Shock", Zone::Library);
    let land = put(&mut game, p, "Forest", Zone::Library);
    let alara = cast_siege(&mut game, p, "Invasion of Alara // Awaken the Maelstrom");
    pass_pair(&mut game);
    act(&mut game, Action::FinishResolutionCasts);
    let object = game.object_ref(second);
    act(&mut game, Action::SelectMilled { object });
    settle(&mut game);
    assert_eq!(game.object_view(first).zone, Zone::Exile);
    assert_eq!(game.object_view(second).zone, Zone::Hand);
    assert_eq!(game.object_view(land).zone, Zone::Library);
    announce_transformed(&mut game, alara);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    choose_target(&mut game, target);
    pay_transformed(&mut game);
    pass_pair(&mut game);
    let object = game.object_ref(artifact);
    act(&mut game, Action::PutHandPermanent { object });
    assert_eq!(game.object_view(artifact).zone, Zone::Battlefield);
    let object = game.object_ref(copied);
    act(&mut game, Action::ChooseEffectObject { object });
    let created = game.controlled_token_ids(p).next().unwrap();
    for card in [copied, copied, created] {
        let object = game.object_ref(card);
        act(&mut game, Action::ChooseEffectObject { object });
    }
    settle(&mut game);
    assert_eq!(game.hand_count(p.other()), 2);
    assert_eq!(game.counter_count(copied, CounterKind::PlusOne), 2);
    assert_eq!(stats(&game, created), (3, 3));
    assert_eq!(game.object_view(target).zone, Zone::Graveyard);
}

#[test]
fn baral_offers_a_cheaper_shared_spell_or_creates_ragavan() {
    let p = Player::P0;
    let mut game = scenario(p);
    put(&mut game, p, "Baral and Kari Zev", Zone::Battlefield);
    let first = put(&mut game, p, "Lightning Strike", Zone::Hand);
    let cheaper = put(&mut game, p, "Shock", Zone::Hand);
    let different = put(&mut game, p, "Divination", Zone::Hand);
    cast(&mut game, first, Some(Target::Player(p.other())));
    pass_pair(&mut game);
    let action = |card| Action::CastFreeDuringResolution {
        object: game.object_ref(card),
        face: CastFace::Normal,
    };
    let valid = action(cheaper);
    let invalid = action(different);
    let mut fallback = game.clone();
    assert!(!game.legal_actions().contains(&invalid));
    act(&mut fallback, Action::FinishResolutionCasts);
    settle(&mut fallback);
    let ragavan = fallback.controlled_token_ids(p).next().unwrap();
    assert!(fallback.object_view(ragavan).has_subtype("Monkey"));
    assert!(fallback.keywords(ragavan).contains(Keywords::HASTE));
    act(&mut game, valid);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    if game
        .legal_actions()
        .contains(&Action::FinishResolutionCasts)
    {
        act(&mut game, Action::FinishResolutionCasts);
    }
    settle(&mut game);
    assert_eq!(game.state.players[p.other().index()].life, 15);
    assert!(game.controlled_token_ids(p).next().is_none());
}

#[test]
fn borborygmos_discards_a_land_before_targeting_and_tucks_exactly_third() {
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Borborygmos and Fblthp", Zone::Hand);
    let enemy = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    let land = put(&mut game, p, "Forest", Zone::Hand);
    cast(&mut game, source, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    let object = game.object_ref(land);
    choose(
        &mut game,
        |action| matches!(action, Action::ChooseHandCard { object: Some(choice) } if *choice == object),
    );
    act(&mut game, Action::ChooseHandCard { object: None });
    assert_eq!(game.object_view(land).zone, Zone::Graveyard);
    choose_target(&mut game, enemy);
    settle(&mut game);
    assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
    activate(&mut game, source, 0, None);
    settle(&mut game);
    let library = &game.state.players[p.index()].library;
    assert_eq!(library[library.len() - 3], source);
}

#[test]
fn djeru_only_offers_a_legendary_creature_to_cast_for_free() {
    let p = Player::P0;
    let mut game = scenario(p);
    let attacker = put(&mut game, p, "Djeru and Hazoret", Zone::Battlefield);
    assert!(
        game.keywords(attacker)
            .contains(Keywords::VIGILANCE.union(Keywords::HASTE))
    );
    put(&mut game, p, "Shock", Zone::Hand);
    put(&mut game, p, "Forest", Zone::Hand);
    assert!(!game.keywords(attacker).contains(Keywords::HASTE));
    let legend = put(&mut game, p, "Inga and Esika", Zone::Library);
    let ordinary = put(&mut game, p, "Hill Giant", Zone::Library);
    open_attack(&mut game, &[attacker]);
    pass_pair(&mut game);
    reject(&mut game, Action::SelectLibrary { card: ordinary });
    act(&mut game, Action::SelectLibrary { card: legend });
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut game, Action::FinishLibrarySelection);
    }
    assert_eq!(game.object_view(legend).zone, Zone::Exile);
    game.state.step = Step::Main2;
    game.give_priority();
    act(
        &mut game,
        Action::AnnounceExileFree {
            card: legend,
            face: CastFace::Normal,
            flash_surcharge: false,
        },
    );
    pay(&mut game);
    assert_eq!(
        game.state.stack.last().unwrap().cast.unwrap().payment,
        [0; 6]
    );
    settle(&mut game);
    assert_eq!(game.object_view(legend).zone, Zone::Battlefield);
}

#[test]
fn ghalta_and_geoderm_use_actual_attackers_and_two_distinct_destinations() {
    let p = Player::P0;
    let mut game = scenario(p);
    let ghalta = put(&mut game, p, "Ghalta and Mavren", Zone::Battlefield);
    let giant = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let bear = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    open_attack(&mut game, &[ghalta, giant, bear]);
    let mut vampires = game.clone();
    for (case, mode) in [(&mut game, 0), (&mut vampires, 1)] {
        act(case, Action::ChooseMode { mode });
        settle(case);
    }
    let dinosaur = game.controlled_token_ids(p).next().unwrap();
    assert_eq!(stats(&game, dinosaur), (3, 3));
    assert!(game.object_view(dinosaur).tapped);
    assert!(game.keywords(dinosaur).contains(Keywords::TRAMPLE));
    let vampires_ids: Vec<_> = vampires.controlled_token_ids(p).collect();
    assert_eq!(vampires_ids.len(), 2);
    assert!(
        vampires_ids
            .into_iter()
            .all(|id| !vampires.object_view(id).tapped
                && vampires.keywords(id).contains(Keywords::LIFELINK))
    );

    let mut game = scenario(p);
    let geoderm = put(&mut game, p, "Rampaging Geoderm", Zone::Battlefield);
    let bearer = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let battle = put(&mut game, p, "@fixture/siege-front", Zone::Battlefield);
    game.add_counter(battle, CounterKind::Defense, 6);
    game.set_battle_protector(game.object_ref(battle), p.other());
    let mut against_player = game.clone();
    open_attack(&mut against_player, &[geoderm, bearer]);
    choose_target(&mut against_player, bearer);
    settle(&mut against_player);
    assert_eq!(stats(&against_player, bearer), (3, 3));
    assert_eq!(
        against_player.counter_count(bearer, CounterKind::PlusOne),
        0
    );

    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    choose(
        &mut game,
        |action| matches!(action, Action::AttackBattle { card, .. } if *card == bearer),
    );
    act(&mut game, Action::FinishAttackers);
    choose_target(&mut game, bearer);
    settle(&mut game);
    assert_eq!(game.counter_count(bearer, CounterKind::PlusOne), 1);
}

#[test]
fn halo_forager_binds_paid_x_before_targeting_opposing_graveyard() {
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Halo Forager", Zone::Hand);
    let opposing = put(&mut game, p.other(), "Shock", Zone::Graveyard);
    let wrong = put(&mut game, p.other(), "Divination", Zone::Graveyard);
    cast(&mut game, source, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    act(&mut game, Action::ChooseX { value: 1 });
    act(
        &mut game,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 1, 0, 0],
        },
    );
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(wrong),
        },
    );
    choose_target(&mut game, opposing);
    pass_pair(&mut game);
    let object = game.object_ref(opposing);
    act(
        &mut game,
        Action::CastExiledDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    if game
        .legal_actions()
        .contains(&Action::FinishResolutionCasts)
    {
        act(&mut game, Action::FinishResolutionCasts);
    }
    settle(&mut game);
    assert_eq!(game.object_view(opposing).zone, Zone::Exile);
    assert_eq!(game.object_view(opposing).owner, p.other());
    assert_eq!(game.state.players[p.other().index()].life, 18);
}

#[test]
fn hidetsugu_reorders_two_hand_cards_then_uses_the_exact_dies_exile() {
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Hidetsugu and Kairi", Zone::Hand);
    let shock = put(&mut game, p, "Shock", Zone::Hand);
    let forest = put(&mut game, p, "Forest", Zone::Hand);
    cast(&mut game, source, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    for card in [forest, shock] {
        let object = game.object_ref(card);
        act(&mut game, Action::Sacrifice { object });
    }
    assert_eq!(game.state.players[p.index()].library.last(), Some(&shock));
    game.apply_damage_batch(&[DamageEvent {
        source: game.damage_source(source),
        target: Target::Card(source),
        amount: 4,
        preventable: true,
        combat: false,
    }]);
    game.state_based_actions();
    game.prepare_triggers();
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    pass_pair(&mut game);
    assert_eq!(game.state.players[p.other().index()].life, 19);
    let object = game.object_ref(shock);
    act(
        &mut game,
        Action::CastExiledDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    if game
        .legal_actions()
        .contains(&Action::FinishResolutionCasts)
    {
        act(&mut game, Action::FinishResolutionCasts);
    }
    settle(&mut game);
    assert_eq!(game.state.players[p.other().index()].life, 17);
    assert_eq!(game.object_view(shock).zone, Zone::Graveyard);
    assert_eq!(game.object_view(forest).zone, Zone::Library);
}

#[test]
fn inga_and_esika_track_only_creature_source_mana_actually_spent() {
    let p = Player::P0;
    let mut game = scenario(p);
    let inga = put(&mut game, p, "Inga and Esika", Zone::Battlefield);
    let creatures = [
        put(&mut game, p, "Grizzly Bears", Zone::Battlefield),
        put(&mut game, p, "Hill Giant", Zone::Battlefield),
        put(&mut game, p, "Grizzly Bears", Zone::Battlefield),
    ];
    let spell = put(&mut game, p, "Hill Giant", Zone::Hand);
    let draw = put(&mut game, p, "Forest", Zone::Library);
    game.state.players[p.index()].mana = [0; 6];
    assert!(game.keywords(creatures[0]).contains(Keywords::VIGILANCE));
    for (card, production) in
        creatures
            .into_iter()
            .zip([[0, 0, 0, 1, 0, 0], [0, 0, 0, 0, 1, 0], [0, 0, 0, 0, 1, 0]])
    {
        choose(
            &mut game,
            |action| matches!(action, Action::TapGrantedMana { card: donor, grantor, production: mana } | Action::AnnounceGrantedMana { card: donor, grantor, production: mana } if *donor == card && grantor.card == inga && *mana == production),
        );
    }
    put(&mut game, p, "Forest", Zone::Battlefield);
    choose(&mut game, |action| matches!(action, Action::TapMana { .. }));
    cast(&mut game, spell, None);
    settle(&mut game);
    assert_eq!(game.object_view(draw).zone, Zone::Hand);
    assert_eq!(game.object_view(spell).zone, Zone::Battlefield);
}

#[test]
fn kogla_resolves_a_hand_activation_with_or_without_a_legal_target() {
    let p = Player::P0;
    let mut game = scenario(p);
    let kogla = put(&mut game, p, "Kogla and Yidaro", Zone::Hand);
    let artifact = put(&mut game, p.other(), "Prophetic Prism", Zone::Battlefield);
    let ordinary = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    let mut no_target = game.clone();
    activate(&mut no_target, kogla, 0, None);
    assert_eq!(no_target.object_view(kogla).zone, Zone::Graveyard);
    settle(&mut no_target);
    assert!(matches!(
        no_target.object_view(kogla).zone,
        Zone::Library | Zone::Hand
    ));
    assert_eq!(no_target.hand_count(p), 1);
    activate(&mut game, kogla, 0, Some(Target::Card(artifact)));
    settle(&mut game);
    assert_eq!(game.object_view(artifact).zone, Zone::Graveyard);
    assert_eq!(game.object_view(ordinary).zone, Zone::Battlefield);
    assert!(matches!(
        game.object_view(kogla).zone,
        Zone::Library | Zone::Hand
    ));
    assert_eq!(game.hand_count(p), 1);
}

#[test]
fn kogla_chooses_between_its_haste_and_fight_entry_modes() {
    let p = Player::P0;
    let mut game = scenario(p);
    let kogla = put(&mut game, p, "Kogla and Yidaro", Zone::Hand);
    let ally = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let foe = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    cast(&mut game, kogla, None);
    pass_pair(&mut game);
    let mut haste = game.clone();
    act(&mut haste, Action::ChooseMode { mode: 0 });
    settle(&mut haste);
    assert!(
        haste
            .keywords(kogla)
            .contains(Keywords::TRAMPLE.union(Keywords::HASTE))
    );
    assert!(haste.on_battlefield(foe));

    act(&mut game, Action::ChooseMode { mode: 1 });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(ally),
        },
    );
    choose_target(&mut game, foe);
    settle(&mut game);
    assert_eq!(game.object_view(foe).zone, Zone::Graveyard);
    assert!(!game.keywords(kogla).contains(Keywords::HASTE));
}

#[test]
fn kroxa_selects_reanimation_only_after_committing_five_graveyard_cards() {
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Kroxa and Kunoros", Zone::Hand);
    let returned = put(&mut game, p, "Hill Giant", Zone::Graveyard);
    let other = put(&mut game, p.other(), "Forest", Zone::Graveyard);
    let fodder: Vec<_> = (0..5)
        .map(|_| put(&mut game, p, "Forest", Zone::Graveyard))
        .collect();
    cast(&mut game, source, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    let object = game.object_ref(other);
    reject(&mut game, Action::ChooseAdditionalCost { object });
    for card in fodder {
        let object = game.object_ref(card);
        act(&mut game, Action::ChooseAdditionalCost { object });
    }
    act(&mut game, Action::PayResolutionMana { payment: [0; 6] });
    choose_target(&mut game, returned);
    settle(&mut game);
    assert_eq!(game.object_view(returned).zone, Zone::Battlefield);
    assert_eq!(game.object_view(other).zone, Zone::Graveyard);
}

#[test]
fn quintorius_bottoms_only_the_spell_cast_with_its_linked_permission() {
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Quintorius, Loremaster", Zone::Battlefield);
    let linked = put(&mut game, p, "Shock", Zone::Graveyard);
    let unlinked = put(&mut game, p, "Divination", Zone::Exile);
    game.begin_step(Step::End);
    game.prepare_triggers();
    choose_target(&mut game, linked);
    settle(&mut game);
    assert_eq!(game.object_view(linked).zone, Zone::Exile);
    let spirit = game.controlled_token_ids(p).next().unwrap();
    assert_eq!(stats(&game, spirit), (3, 2));
    game.state.step = Step::Main1;
    game.give_priority();
    start_activation(&mut game, source, 0);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(unlinked),
        },
    );
    choose_target(&mut game, linked);
    let object = game.object_ref(spirit);
    act(&mut game, Action::ChooseAdditionalCost { object });
    pay(&mut game);
    settle(&mut game);
    let bottom_route = |card| Action::AnnounceExileFreeWithBottomReplacement {
        card,
        face: CastFace::Normal,
        flash_surcharge: false,
    };
    reject(&mut game, bottom_route(unlinked));
    act(&mut game, bottom_route(linked));
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].library.first(), Some(&linked));
    assert_eq!(game.object_view(unlinked).zone, Zone::Exile);
    assert_eq!(game.state.players[p.other().index()].life, 18);
}

#[test]
fn rankle_chooses_all_three_and_amplifies_later_player_and_battle_damage() {
    let p = Player::P0;
    let mut game = scenario(p);
    let rankle = put(&mut game, p, "Rankle and Torbran", Zone::Battlefield);
    let friendly = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let hostile = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    let battle = put(&mut game, p, "@fixture/siege-front", Zone::Battlefield);
    game.add_counter(battle, CounterKind::Defense, 6);
    combat_hit(&mut game, rankle, p.other());
    let mut none = game.clone();
    act(&mut none, Action::ChooseMode { mode: 0 });
    assert!(none.state.stack.is_empty());
    assert_eq!(treasure_count(&none, p), 0);
    act(&mut game, Action::ChooseMode { mode: 7 });
    pass_pair(&mut game);
    for card in [friendly, hostile] {
        let object = game.object_ref(card);
        act(&mut game, Action::Sacrifice { object });
    }
    assert_eq!(treasure_count(&game, p), 1);
    assert_eq!(treasure_count(&game, p.other()), 1);
    let source = game.damage_source(rankle);
    game.apply_damage_batch(&[
        DamageEvent {
            source,
            target: Target::Player(p.other()),
            amount: 1,
            preventable: true,
            combat: false,
        },
        DamageEvent {
            source,
            target: Target::Card(battle),
            amount: 1,
            preventable: true,
            combat: false,
        },
    ]);
    assert!(!game.advance_replacements(false));
    assert_eq!(game.state.players[p.other().index()].life, 15);
    assert_eq!(game.counter_count(battle, CounterKind::Defense), 3);
}

#[test]
fn thalia_changes_land_allowance_and_opposing_entry_before_attack_sacrifice() {
    let p = Player::P0;
    let mut game = scenario(p);
    let thalia = put(
        &mut game,
        p,
        "Thalia and The Gitrog Monster",
        Zone::Battlefield,
    );
    let first = put(&mut game, p, "Forest", Zone::Hand);
    let second = put(&mut game, p, "Forest", Zone::Hand);
    act(&mut game, Action::PlayLand { card: first });
    act(&mut game, Action::PlayLand { card: second });
    let mut opponent = game.clone();
    opponent.state.active = p.other();
    opponent.give_priority();
    let opposing_creature = put(&mut opponent, p.other(), "Grizzly Bears", Zone::Hand);
    cast(&mut opponent, opposing_creature, None);
    settle(&mut opponent);
    assert!(opponent.object_view(opposing_creature).tapped);

    let draw = put(&mut game, p, "Forest", Zone::Library);
    open_attack(&mut game, &[thalia]);
    pass_pair(&mut game);
    let object = game.object_ref(second);
    act(&mut game, Action::Sacrifice { object });
    assert_eq!(game.object_view(second).zone, Zone::Graveyard);
    assert_eq!(game.object_view(draw).zone, Zone::Hand);
}

#[test]
fn zimone_repeats_after_the_first_tapped_land_enables_the_threshold() {
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Zimone and Dina", Zone::Battlefield);
    let sacrifice = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    for _ in 0..7 {
        put(&mut game, p, "Forest", Zone::Battlefield);
    }
    let second = put(&mut game, p, "Forest", Zone::Library);
    let first = put(&mut game, p, "Forest", Zone::Library);
    start_activation(&mut game, source, 0);
    let object = game.object_ref(sacrifice);
    act(&mut game, Action::ChooseAdditionalCost { object });
    pay(&mut game);
    pass_pair(&mut game);
    for card in [first, second] {
        let object = game.object_ref(card);
        act(&mut game, Action::PutHandLand { object });
        assert!(game.object_view(card).tapped);
    }
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 22);
    assert_eq!(game.state.players[p.other().index()].life, 18);
}

#[test]
fn realmbreaker_returns_the_milled_land_and_exiles_it_upon_departure() {
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(
        &mut game,
        p,
        "Realmbreaker, the Invasion Tree",
        Zone::Battlefield,
    );
    let old_land = put(&mut game, p.other(), "Forest", Zone::Graveyard);
    let land = put(&mut game, p.other(), "Forest", Zone::Library);
    activate(&mut game, source, 0, Some(Target::Player(p.other())));
    pass_pair(&mut game);
    let object = game.object_ref(land);
    choose(
        &mut game,
        |action| matches!(action, Action::SelectLand { object: target } if *target == object),
    );
    assert_eq!(game.object_view(land).zone, Zone::Battlefield);
    assert_eq!(game.object_view(land).controller, p);
    assert!(game.object_view(land).tapped);
    assert_eq!(game.object_view(old_land).zone, Zone::Graveyard);
    game.move_object(land, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Exile);
    assert_eq!(game.object_view(land).owner, p.other());
}

#[test]
fn orthion_pays_for_one_or_five_exact_copies_and_sacrifices_each_cohort() {
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(
        &mut game,
        p,
        "Orthion, Hero of Lavabrink",
        Zone::Battlefield,
    );
    let rider = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let hostile = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    let mut five = game.clone();
    for (case, slot, count) in [(&mut game, 0, 1), (&mut five, 1, 5)] {
        let mut end_step = case.clone();
        end_step.state.step = Step::End;
        assert!(!end_step.legal_actions().iter().any(|action|
            matches!(action, Action::AnnounceActivate { card, ability, .. } if *card == source && *ability == slot)
        ));
        start_activation(case, source, slot);
        for card in [source, hostile] {
            reject(
                case,
                Action::ChooseTarget {
                    target: Target::Card(card),
                },
            );
        }
        choose_target(case, rider);
        pay(case);
        settle(case);
        assert!(case.object_view(source).tapped);
        let copies: Vec<_> = case.controlled_token_ids(p).collect();
        assert_eq!(copies.len(), count);
        assert!(!case.keywords(rider).contains(Keywords::HASTE));
        for copy in copies {
            assert_eq!(stats(case, copy), (2, 2));
            assert!(case.keywords(copy).contains(Keywords::HASTE));
            assert!(
                !case
                    .copiable_recipe(case.object_ref(copy))
                    .intrinsic_keywords()
                    .contains(Keywords::HASTE)
            );
        }
        case.state.step = Step::Main2;
        pass_pair(case);
        settle(case);
        assert!(case.controlled_token_ids(p).next().is_none());
        assert!(case.on_battlefield(rider));
    }
}

#[test]
fn zurgo_coalesces_two_dragons_per_recipient_and_returns_one_exact_contributor() {
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Zurgo and Ojutai", Zone::Hand);
    let dragon = put(&mut game, p.other(), "Shivan Dragon", Zone::Battlefield);
    game.change_controller(game.object_ref(dragon), p);
    let bystander = put(&mut game, p, "Shivan Dragon", Zone::Battlefield);
    let bear = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    cast(&mut game, source, None);
    settle(&mut game);
    assert!(
        game.keywords(source).contains(
            Keywords::FLYING
                .union(Keywords::HASTE)
                .union(Keywords::HEXPROOF)
        )
    );
    let low = put(&mut game, p, "Forest", Zone::Library);
    let kept = put(&mut game, p, "Shock", Zone::Library);
    let top = put(&mut game, p, "Hill Giant", Zone::Library);
    let damage = [source, dragon, bear].map(|card| DamageEvent {
        source: game.damage_source(card),
        target: Target::Player(p.other()),
        amount: 2,
        preventable: true,
        combat: true,
    });
    game.apply_damage_batch(&damage);
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 1);
    pass_pair(&mut game);
    assert!(
        game.legal_actions()
            .contains(&Action::SelectLibrary { card: kept })
    );
    assert!(game.observe(p.other()).library_selection.is_none());
    act(&mut game, Action::SelectLibrary { card: kept });
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut game, Action::FinishLibrarySelection);
    }
    for card in [top, low] {
        act(&mut game, Action::OrderLibraryBottom { card });
    }
    assert_eq!(game.object_view(kept).zone, Zone::Hand);
    assert_eq!(&game.state.players[p.index()].library[..2], &[low, top]);
    assert!(
        !game
            .observe(p.other())
            .known_hand
            .contains(&game.object_ref(kept))
    );
    let select = |card| Action::ChooseEffectObject {
        object: game.object_ref(card),
    };
    let valid = select(dragon);
    for card in [bear, bystander] {
        assert!(!game.legal_actions().contains(&select(card)));
    }
    act(&mut game, valid);
    assert_eq!(game.object_view(dragon).zone, Zone::Hand);
    assert_eq!(game.object_view(dragon).owner, p.other());
    assert!(game.on_battlefield(source));
}

#[test]
fn realmbreaker_pays_its_sacrifice_before_recruiting_multiple_praetors() {
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(
        &mut game,
        p,
        "Realmbreaker, the Invasion Tree",
        Zone::Battlefield,
    );
    let unsuited = put(&mut game, p, "Hill Giant", Zone::Library);
    let praetors = [
        "Vorinclex // The Grand Evolution",
        "Urabrask // The Great Work",
    ]
    .map(|name| put(&mut game, p, name, Zone::Library));
    activate(&mut game, source, 1, None);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    pass_pair(&mut game);
    reject(&mut game, Action::ChooseSearch { card: unsuited });
    for card in praetors {
        act(&mut game, Action::ChooseSearch { card });
    }
    act(&mut game, Action::FinishSearch);
    assert!(
        praetors
            .into_iter()
            .all(|id| game.on_battlefield(id) && !game.object_view(id).tapped)
    );
    assert_eq!(game.object_view(unsuited).zone, Zone::Library);
}
