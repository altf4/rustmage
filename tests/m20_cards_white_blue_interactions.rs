//! Core Set 2020 white and blue timing and zone interactions.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn aether_gust_moves_a_qualifying_uncounterable_spell_to_its_owners_chosen_position() {
    let owner = Player::P0;
    let caster = owner.other();
    let mut game = scenario(owner);
    let gust = put(&mut game, caster, "Aether Gust", Zone::Hand);
    let spell = put(&mut game, owner, "Thrun, Breaker of Silence", Zone::Hand);
    let white = put(&mut game, owner, "Healer's Hawk", Zone::Battlefield);
    cast(&mut game, spell, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::AnnounceCast { card: gust });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(white),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Spell(spell),
        },
    );
    pay(&mut game);
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(owner));

    let object = game.object_ref(spell);
    for destination in [LibraryDestination::Top, LibraryDestination::Bottom] {
        let mut branch = game.clone();
        act(
            &mut branch,
            Action::ChooseLibraryDestination {
                object,
                destination,
            },
        );
        assert_eq!(branch.object_view(spell).zone, Zone::Library);
        assert!(branch.state.stack.is_empty());
        let library = &branch.state.players[owner.index()].library;
        assert_eq!(
            if destination == LibraryDestination::Top {
                library.last()
            } else {
                library.first()
            },
            Some(&spell)
        );
    }
}

#[test]
fn atemsis_can_reveal_six_distinct_mana_values_after_noncombat_damage() {
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let atemsis = put(&mut game, player, "Atemsis, All-Seeing", Zone::Battlefield);
    let revealed = [
        "Forest",
        "Shock",
        "Abrade",
        "Murder",
        "Hill Giant",
        "Serra Angel",
    ]
    .map(|name| put(&mut game, player, name, Zone::Hand));
    put(&mut game, player, "Opt", Zone::Hand);
    let hexproof = put(
        &mut game,
        opponent,
        "Leyline of Sanctity",
        Zone::Battlefield,
    );
    assert!(game.on_battlefield(hexproof));
    let source = game.damage_source(atemsis);
    game.apply_damage_batch(&[DamageEvent {
        preventable: true,
        source,
        target: Target::Player(opponent),
        amount: 1,
        combat: false,
    }]);
    game.prepare_triggers();
    pass_pair(&mut game);
    assert!(game.observe(opponent).known_hand.is_empty());

    let mut declined = game.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    settle(&mut declined);
    assert!(declined.observe(opponent).known_hand.is_empty());
    assert_eq!(declined.outcome(), None);

    let mut five = game.clone();
    five.move_object(revealed[4], Zone::Graveyard);
    act(&mut five, Action::ChooseOptional { accept: true });
    settle(&mut five);
    assert_eq!(five.outcome(), None);
    for card in revealed.into_iter().filter(|&id| id != revealed[4]) {
        assert!(
            five.observe(opponent)
                .known_hand
                .contains(&five.object_ref(card))
        );
    }

    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.outcome(), Some(Outcome::Winner(player)));
}

#[test]
fn brought_back_returns_only_fresh_battlefield_arrivals_and_attaches_an_aura_without_targeting() {
    let player = Player::P0;
    let mut game = scenario(player);
    let brought = put(&mut game, player, "Brought Back", Zone::Hand);
    let aura = put(&mut game, player, "Pacifism", Zone::Hand);
    let entrant = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let existing = put(
        &mut game,
        player.other(),
        "Sphinx of the Final Word",
        Zone::Battlefield,
    );
    cast(&mut game, aura, Some(Target::Card(entrant)));
    settle(&mut game);
    assert_eq!(
        game.object_view(aura).attached_to,
        Some(game.object_ref(entrant))
    );
    game.move_object(aura, Zone::Graveyard);
    game.move_object(entrant, Zone::Graveyard);
    let discarded = put(&mut game, player, "Forest", Zone::Hand);
    game.move_object(discarded, Zone::Graveyard);

    act(&mut game, Action::AnnounceCast { card: brought });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(discarded),
        },
    );
    for id in [entrant, aura] {
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    pay(&mut game);
    pass_pair(&mut game);
    let simultaneous = game.object_ref(entrant);
    reject(
        &mut game,
        Action::ChooseAuraAttachment {
            object: simultaneous,
        },
    );
    let object = game.object_ref(existing);
    act(&mut game, Action::ChooseAuraAttachment { object });
    settle(&mut game);
    for id in [aura, entrant] {
        assert_eq!(game.object_view(id).zone, Zone::Battlefield);
        assert!(game.object_view(id).tapped);
    }
    assert_eq!(game.object_view(aura).attached_to, Some(object));
    assert_eq!(game.object_view(discarded).zone, Zone::Graveyard);
}

#[test]
fn bishop_of_wings_observes_itself_and_other_angels_that_die_in_one_batch() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let nexus = put(&mut game, player, "Maskwood Nexus", Zone::Battlefield);
    let angel = put(&mut game, player, "Healer's Hawk", Zone::Battlefield);
    let opposing = put(&mut game, opponent, "Serra Angel", Zone::Battlefield);
    let bishop = put(&mut game, player, "Bishop of Wings", Zone::Hand);
    cast(&mut game, bishop, None);
    settle(&mut game);
    assert!(game.object_view(bishop).has_subtype("Angel"));
    assert_eq!(game.state.players[player.index()].life, 24);

    let cleansing = put(&mut game, player, "Planar Cleansing", Zone::Hand);
    cast(&mut game, cleansing, None);
    pass_pair(&mut game);
    for id in [nexus, angel, opposing, bishop] {
        assert_eq!(game.object_view(id).zone, Zone::Graveyard);
    }
    for _ in 0..8 {
        if game.state.stack.is_empty()
            && game.state.pending_triggers.is_empty()
            && game.state.pending == Pending::Priority
        {
            break;
        }
        choose(&mut game, |action| {
            matches!(action, Action::Pass | Action::PutTrigger { .. })
        });
    }
    let spirits: Vec<_> = game
        .state
        .objects
        .iter()
        .enumerate()
        .filter_map(|(id, object)| {
            (object.card == Card::from_catalogue_id(5342) && object.zone == Zone::Battlefield)
                .then(|| game.object_view(id as CardId))
        })
        .collect();
    assert_eq!(spirits.len(), 2);
    assert!(spirits.iter().all(|spirit| {
        spirit.controller == player
            && spirit.has_subtype("Spirit")
            && spirit.keywords.contains(Keywords::FLYING)
    }));
}

#[test]
fn loxodon_lifechanter_samples_toughness_at_entry_resolution_and_life_at_pump_resolution() {
    let player = Player::P1;
    let mut game = scenario(player);
    game.state.players[player.index()].life = 5;
    let source = put(&mut game, player, "Loxodon Lifechanter", Zone::Hand);
    let friend = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    put(&mut game, player.other(), "Serra Angel", Zone::Battlefield);
    cast(&mut game, source, None);
    pass_pair(&mut game);
    let growth = put(&mut game, player, "Giant Growth", Zone::Hand);
    cast(&mut game, growth, Some(Target::Card(friend)));
    pass_pair(&mut game);
    pass_pair(&mut game);

    let mut declined = game.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    assert_eq!(declined.state.players[player.index()].life, 5);
    act(&mut game, Action::ChooseOptional { accept: true });
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 11);

    act(
        &mut game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    pay(&mut game);
    let response = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, response, Some(Target::Player(player)));
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 9);
    assert_eq!(stats(&game, source), (13, 15));
}
