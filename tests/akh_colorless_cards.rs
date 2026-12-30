use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const COLORLESS: Mana = [0, 0, 0, 0, 0, 1];

fn ability(card: CardId, index: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability: index,
        counter_payment: Counters::default(),
    }
}

fn mana(card: CardId, index: u16, production: Mana) -> Action {
    Action::AnnounceMana {
        card,
        ability: index,
        counter_payment: Counters::default(),
        production,
    }
}

fn activate(game: &mut Game, source: CardId, index: u16, target: Option<Target>) {
    act(game, ability(source, index));
    if let Some(target) = target {
        act(game, Action::ChooseTarget { target });
    }
    finish_price(game);
}

fn finish_price(game: &mut Game) {
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn pass(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn fixed_factories_keep_their_exact_copiable_values() {
    for (factory, subtype, color, power, toughness, deathtouch) in [
        (17522, "Insect", 4, 1, 1, false),
        (17523, "Beast", 16, 4, 2, false),
        (17524, "Hippo", 16, 3, 3, false),
        (17525, "Snake", 16, 1, 1, true),
        (17526, "Wurm", 16, 5, 5, false),
    ] {
        let mut game = scenario(P);
        let blueprint = Card::from_catalogue_id(factory);
        game.create_tokens(P, blueprint, 1, false);
        assert!(!game.advance_entries());
        let token = game.controlled_token_ids(P).next().unwrap();
        let view = game.object_view(token);
        let stats = game.stats(token);
        assert_eq!(view.card, blueprint);
        assert!(view.has_subtype(subtype));
        assert_eq!(
            (view.colors, stats.power, stats.toughness),
            (color, power, toughness)
        );
        assert_eq!(view.keywords.contains(Keywords::DEATHTOUCH), deathtouch);
    }
}

#[test]
fn the_actual_gideon_emblem_uses_its_controllers_live_gideon() {
    let mut game = scenario(P);
    let walker = put(&mut game, P, "Gideon, the Oathsworn", Zone::Hand);
    cast(&mut game, walker, None);
    settle(&mut game);
    game.create_emblem(P, Card::from_catalogue_id(17527));
    game.state.players[P.index()].life = 0;
    assert_eq!(game.state_based_game_losses(), [false, false]);
    game.try_win_game(Q);
    assert_eq!(game.outcome(), None);

    game.state.players[P.index()].life = 20;
    game.change_controller(game.object_ref(walker), Q);
    game.state.players[P.index()].life = 0;
    assert_eq!(game.state_based_game_losses(), [true, false]);
    game.try_win_game(Q);
    assert_eq!(game.outcome(), Some(Outcome::Winner(Q)));
}

#[test]
fn cycling_duals_enter_tapped_make_both_colors_and_cycle_for_two() {
    for (name, colors) in [
        ("Canyon Slough", [2, 3]),
        ("Fetid Pools", [1, 2]),
        ("Irrigated Farmland", [0, 1]),
        ("Scattered Groves", [4, 0]),
        ("Sheltered Thicket", [3, 4]),
    ] {
        let mut game = scenario(P);
        let land = put(&mut game, P, name, Zone::Hand);
        game.state.players[P.index()].mana = COLORLESS;
        reject(&mut game, ability(land, 0));
        let mut cycle = game.clone();
        cycle.state.players[P.index()].mana[5] = 2;
        let top = cycle.top_library_card(P).unwrap();
        activate(&mut cycle, land, 0, None);
        settle(&mut cycle);
        assert_eq!(cycle.state.players[P.index()].mana, [0; 6]);
        assert_eq!(cycle.object_view(land).zone, Zone::Graveyard);
        assert_eq!(cycle.object_view(top).zone, Zone::Hand);
        game.state.players[P.index()].mana = [0; 6];
        act(&mut game, Action::PlayLand { card: land });
        assert!(game.object_view(land).tapped);
        game.untap_objects(&[land], untap_rules::UntapCause::Effect);
        let productions = game
            .legal_actions()
            .into_iter()
            .filter(|action| {
                matches!(action, Action::TapMana { card }
                    | Action::ActivateMana { card, .. }
                        | Action::TapGrantedMana { card, .. }
                    | Action::AnnounceMana { card, .. } if *card == land)
            })
            .map(|route| {
                let mut branch = game.clone();
                act(&mut branch, route);
                finish_price(&mut branch);
                assert!(branch.object_view(land).tapped);
                branch.state.players[P.index()].mana
            })
            .collect::<Vec<_>>();
        let expected = colors.map(|color| {
            let mut colored = [0; 6];
            colored[color] = 1;
            colored
        });
        assert_eq!(productions.len(), expected.len(), "{name}");
        assert!(
            expected.iter().all(|color| productions.contains(color)),
            "{name}"
        );
    }
}

#[test]
fn cataracts_pays_five_for_mixed_colors_and_is_indestructible() {
    let mut game = scenario(P);
    let land = put(&mut game, P, "Cascading Cataracts", Zone::Hand);
    act(&mut game, Action::PlayLand { card: land });
    assert!(
        game.object_view(land)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );
    let mut single = game.clone();
    single.state.players[P.index()].mana = [0; 6];
    act(&mut single, mana(land, 0, COLORLESS));
    finish_price(&mut single);
    assert_eq!(single.state.players[P.index()].mana, COLORLESS);
    let mixed = [2, 0, 1, 0, 2, 0];
    game.state.players[P.index()].mana = [0, 0, 0, 0, 0, 4];
    reject(&mut game, mana(land, 1, mixed));
    game.state.players[P.index()].mana[5] = 5;
    reject(&mut game, mana(land, 1, [0, 0, 0, 0, 0, 5]));
    act(&mut game, mana(land, 1, mixed));
    finish_price(&mut game);
    assert_eq!(game.state.players[P.index()].mana, mixed);
    assert!(game.object_view(land).tapped);
    assert!(game.state.stack.is_empty());
}

#[test]
fn dunes_pays_elsewhere_and_sacrifices_only_at_sorcery_speed() {
    let mut game = scenario(P);
    let dunes = put(&mut game, P, "Grasping Dunes", Zone::Battlefield);
    let creature = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    game.state.players[P.index()].mana = [0; 6];
    reject(&mut game, ability(dunes, 1));
    let mut tap = game.clone();
    act(&mut tap, mana(dunes, 0, COLORLESS));
    finish_price(&mut tap);
    assert_eq!(tap.state.players[P.index()].mana, COLORLESS);
    game.state.players[P.index()].mana = COLORLESS;
    let mut end = game.clone();
    end.begin_step(Step::End);
    reject(&mut end, ability(dunes, 1));
    activate(&mut game, dunes, 1, Some(Target::Card(creature)));
    settle(&mut game);
    assert_eq!(game.object_view(dunes).zone, Zone::Graveyard);
    assert_eq!(game.counter_count(creature, CounterKind::MinusOne), 1);
}

#[test]
fn throne_samples_only_its_controllers_tapped_creatures_on_resolution() {
    let mut game = scenario(P);
    let throne = put(&mut game, P, "Throne of the God-Pharaoh", Zone::Hand);
    cast(&mut game, throne, None);
    settle(&mut game);
    let ready = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let stays = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let opposing = put(&mut game, Q, "Serra Angel", Zone::Battlefield);
    let land = put(&mut game, P, "Island", Zone::Battlefield);
    for card in [ready, stays, opposing, land] {
        game.state.objects[card as usize].tapped = true;
    }
    let mut opponents_end = game.clone();
    opponents_end.state.active = Q;
    opponents_end.begin_step(Step::End);
    opponents_end.prepare_triggers();
    assert!(opponents_end.state.stack.is_empty());
    let forest = put(&mut game, P, "Forest", Zone::Battlefield);
    let untap = put(&mut game, P, "Stony Strength", Zone::Hand);
    game.begin_step(Step::End);
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 1);
    act(&mut game, Action::TapMana { card: forest });
    cast(&mut game, untap, Some(Target::Card(ready)));
    settle(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 19);
    assert_eq!(game.state.players[P.index()].life, 20);
}

#[test]
fn watchers_require_two_public_choices_and_exile_the_others_together() {
    let mut game = scenario(P);
    let watchers = put(&mut game, P, "Watchers of the Dead", Zone::Battlefield);
    let cards = ["Grizzly Bears", "Forest", "Mountain", "Shock"]
        .map(|name| put(&mut game, Q, name, Zone::Graveyard));
    let foreign = put(&mut game, P, "Grizzly Bears", Zone::Graveyard);
    activate(&mut game, watchers, 0, None);
    assert_eq!(game.object_view(watchers).zone, Zone::Exile);
    pass(&mut game);
    assert_eq!(game.actor(), Some(Q));
    let candidates = game.observe(P).effect_choice.unwrap().candidates;
    assert_eq!(
        candidates,
        game.observe(Q).effect_choice.unwrap().candidates
    );
    assert_eq!(candidates.len(), cards.len());
    reject(&mut game, Action::FinishEffectChoice);
    let selected = cards.map(|card| game.object_ref(card));
    act(
        &mut game,
        Action::ChooseEffectObject {
            object: selected[0],
        },
    );
    reject(
        &mut game,
        Action::ChooseEffectObject {
            object: selected[0],
        },
    );
    for card in selected {
        assert_eq!(game.object_view(card.card).zone, Zone::Graveyard);
    }
    act(
        &mut game,
        Action::ChooseEffectObject {
            object: selected[1],
        },
    );
    settle(&mut game);
    for (i, card) in cards.into_iter().enumerate() {
        assert_eq!(
            game.object_view(card).zone,
            if i < 2 { Zone::Graveyard } else { Zone::Exile }
        );
    }
    assert_eq!(game.object_view(foreign).zone, Zone::Graveyard);
}

#[test]
fn pyramid_places_bricks_as_a_mana_ability_and_adds_three_at_threshold() {
    let mut game = scenario(P);
    let pyramid = put(&mut game, P, "Pyramid of the Pantheon", Zone::Battlefield);
    let three = [0, 0, 0, 3, 0, 0];
    game.state.players[P.index()].mana = [0, 0, 0, 0, 0, 6];
    for count in 1..=3u32 {
        reject(&mut game, mana(pyramid, 1, three));
        act(&mut game, mana(pyramid, 0, [0, 1, 0, 0, 0, 0]));
        let payment = [0, 0, 0, 0, 0, 2];
        act(&mut game, Action::PayCosts { payment });
        assert_eq!(
            game.state.players[P.index()].mana,
            [0, count, 0, 0, 0, 6 - 2 * count]
        );
        assert_eq!(
            game.counter_count(pyramid, CounterKind::Brick),
            u64::from(count)
        );
        assert!(game.state.stack.is_empty());
        game.untap_objects(&[pyramid], untap_rules::UntapCause::Effect);
    }
    reject(&mut game, mana(pyramid, 1, [0, 1, 0, 2, 0, 0]));
    act(&mut game, mana(pyramid, 1, three));
    finish_price(&mut game);
    assert_eq!(game.state.players[P.index()].mana, [0, 3, 0, 3, 0, 0]);
}

#[test]
fn luxa_gains_life_and_still_builds_bricks_when_life_gain_is_forbidden() {
    let mut game = scenario(P);
    let shrine = put(&mut game, P, "Luxa River Shrine", Zone::Battlefield);
    reject(&mut game, ability(shrine, 1));
    game.add_counter(shrine, CounterKind::Brick, 2);
    let mut stopped = game.clone();
    stopped.state.players[P.index()].cannot_gain_life_until_cleanup = true;
    activate(&mut stopped, shrine, 0, None);
    settle(&mut stopped);
    assert_eq!(stopped.state.players[P.index()].life, 20);
    assert_eq!(stopped.counter_count(shrine, CounterKind::Brick), 3);
    activate(&mut game, shrine, 0, None);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 21);
    assert_eq!(game.counter_count(shrine, CounterKind::Brick), 3);
    game.untap_objects(&[shrine], untap_rules::UntapCause::Effect);
    game.state.players[P.index()].mana = [0; 6];
    activate(&mut game, shrine, 1, None);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 23);
}

#[test]
fn oracle_vault_keeps_exact_exiled_results_for_each_printed_price() {
    let mut game = scenario(P);
    let vault = put(&mut game, P, "Oracle's Vault", Zone::Battlefield);
    let spell = put(&mut game, P, "Grizzly Bears", Zone::Library);
    let excluded = put(&mut game, P, "Grizzly Bears", Zone::Exile);
    assert_eq!(game.top_library_card(P), Some(spell));
    let free = Action::AnnounceExileFree {
        card: spell,
        face: CastFace::Normal,
        flash_surcharge: false,
    };
    let mut paid = game.clone();
    reject(&mut paid, ability(vault, 1));
    activate(&mut paid, vault, 0, None);
    settle(&mut paid);
    assert_eq!(paid.counter_count(vault, CounterKind::Brick), 1);
    assert_eq!(paid.object_view(spell).zone, Zone::Exile);
    reject(&mut paid, Action::AnnounceExile { card: excluded });
    reject(&mut paid, free.clone());

    let mut returned = paid.clone();
    let original = returned.object_ref(spell);
    returned.move_object(spell, Zone::Hand);
    returned.move_object(spell, Zone::Exile);
    assert_ne!(returned.object_ref(spell), original);
    reject(&mut returned, Action::AnnounceExile { card: spell });
    reject(&mut returned, free.clone());

    act(&mut paid, Action::AnnounceExile { card: spell });
    finish_price(&mut paid);
    settle(&mut paid);
    assert!(paid.on_battlefield(spell));
    game.add_counter(vault, CounterKind::Brick, 3);
    game.state.players[P.index()].mana = [0; 6];
    activate(&mut game, vault, 1, None);
    settle(&mut game);
    act(&mut game, free);
    finish_price(&mut game);
    settle(&mut game);
    assert!(game.on_battlefield(spell));
    assert_eq!(game.state.players[P.index()].mana, [0; 6]);
    assert_eq!(game.counter_count(vault, CounterKind::Brick), 3);
}

#[test]
fn monuments_reduce_only_their_color_and_trigger_on_any_creature_spell() {
    for (index, (name, spell, color)) in [
        ("Bontu's Monument", "Dune Beetle", 2),
        ("Hazoret's Monument", "Viashino Pyromancer", 3),
        ("Kefnet's Monument", "Omenspeaker", 1),
        ("Oketra's Monument", "Daybreak Chaplain", 0),
        ("Rhonas's Monument", "Grizzly Bears", 4),
    ]
    .into_iter()
    .enumerate()
    {
        let mut game = scenario(P);
        let monument = put(&mut game, P, name, Zone::Battlefield);
        let spell = put(&mut game, P, spell, Zone::Hand);
        let unlike = put(
            &mut game,
            P,
            if color == 2 {
                "Grizzly Bears"
            } else {
                "Dune Beetle"
            },
            Zone::Hand,
        );
        let ours = put(&mut game, P, "Hill Giant", Zone::Battlefield);
        let theirs = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
        game.state.objects[theirs as usize].tapped = true;
        let spare = put(&mut game, P, "Shock", Zone::Hand);
        let mut priced = game.clone();
        priced.state.players[P.index()].mana = [0; 6];
        priced.state.players[P.index()].mana[color] = 1;
        let mut wrong_color = priced.clone();
        let unlike_color = if color == 2 { 4 } else { 2 };
        wrong_color.state.players[P.index()].mana = [0; 6];
        wrong_color.state.players[P.index()].mana[unlike_color] = 1;
        reject(&mut wrong_color, Action::AnnounceCast { card: unlike });
        let mut absent = priced.clone();
        absent.move_object(monument, Zone::Exile);
        reject(&mut absent, Action::AnnounceCast { card: spell });
        cast(&mut priced, spell, None);
        assert_eq!(priced.state.players[P.index()].mana, [0; 6], "{name}");

        cast(&mut game, unlike, None);
        match index {
            1 => {
                pass(&mut game);
                act(&mut game, Action::Discard { card: spare });
            }
            2 | 4 => {
                let (invalid, valid) = if index == 2 {
                    (ours, theirs)
                } else {
                    (theirs, ours)
                };
                reject(
                    &mut game,
                    Action::ChooseTarget {
                        target: Target::Card(invalid),
                    },
                );
                act(
                    &mut game,
                    Action::ChooseTarget {
                        target: Target::Card(valid),
                    },
                );
            }
            _ => {}
        }
        settle(&mut game);
        match index {
            0 => assert_eq!(
                [
                    game.state.players[P.index()].life,
                    game.state.players[Q.index()].life
                ],
                [21, 19]
            ),
            1 => {
                assert_eq!(game.object_view(spare).zone, Zone::Graveyard);
                assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
            }
            2 => {
                assert_eq!(
                    game.observe(P).next_controller_untap_locks,
                    [game.object_ref(theirs)]
                );
                game.state.step = Step::End;
                pass(&mut game);
                assert!(game.object_view(theirs).tapped);
                assert!(game.observe(P).next_controller_untap_locks.is_empty());
            }
            3 => {
                let warrior = game.object_view(game.controlled_token_ids(P).next().unwrap());
                assert!(warrior.has_subtype("Warrior"));
                assert!(warrior.keywords.contains(Keywords::VIGILANCE));
            }
            4 => {
                assert_eq!(game.stats(ours).power, 5);
                assert!(game.object_view(ours).keywords.contains(Keywords::TRAMPLE));
            }
            _ => unreachable!(),
        }
    }
}

#[test]
fn edifice_uses_bricks_and_freezes_exact_combat_and_activation_routes() {
    let mut game = scenario(P);
    let edifice = put(&mut game, P, "Edifice of Authority", Zone::Battlefield);
    let elf = put(&mut game, P, "Llanowar Elves", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let target = Some(Target::Card(elf));
    let elf_mana = Action::TapMana { card: elf };
    reject(&mut game, ability(edifice, 1));
    game.add_counter(edifice, CounterKind::Brick, 2);
    activate(&mut game, edifice, 0, target);
    settle(&mut game);
    assert_eq!(game.counter_count(edifice, CounterKind::Brick), 3);
    let mut first = game.clone();
    assert!(first.legal_actions().contains(&elf_mana));
    first.begin_step(Step::BeginCombat);
    first.give_priority();
    pass(&mut first);
    assert_eq!(first.state.pending, Pending::Attackers);
    reject(&mut first, Action::Attack { card: elf });

    game.untap_objects(&[edifice], untap_rules::UntapCause::Effect);
    activate(&mut game, edifice, 1, target);
    settle(&mut game);
    reject(&mut game, elf_mana);
    assert_eq!(game.counter_count(edifice, CounterKind::Brick), 3);
    game.state.step = Step::End;
    pass(&mut game);
    assert_eq!(game.state.active, Q);
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    pass(&mut game);
    act(&mut game, Action::Attack { card: enemy });
    act(&mut game, Action::FinishAttackers);
    pass(&mut game);
    reject(
        &mut game,
        Action::Block {
            blocker: elf,
            attacker: enemy,
        },
    );
}

#[test]
fn tools_discount_own_graveyard_abilities_and_tap_any_own_zombie_for_mill() {
    let mut game = scenario(P);
    let skeleton = put(&mut game, P, "Reassembling Skeleton", Zone::Graveyard);
    game.state.players[P.index()].mana = [0, 0, 1, 0, 0, 0];
    reject(&mut game, ability(skeleton, 0));
    let tools = put(&mut game, P, "Embalmer's Tools", Zone::Battlefield);
    activate(&mut game, skeleton, 0, None);
    settle(&mut game);
    assert!(game.on_battlefield(skeleton));
    assert!(game.object_view(skeleton).tapped);
    assert_eq!(game.state.players[P.index()].mana, [0; 6]);
    let zombie = put(&mut game, P, "Walking Corpse", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Walking Corpse", Zone::Battlefield);
    game.state.objects[zombie as usize].summoning_sick = true;
    let top = game.top_library_card(Q).unwrap();
    act(&mut game, ability(tools, 0));
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    let foreign = Action::ChooseAdditionalCost {
        object: game.object_ref(enemy),
    };
    reject(&mut game, foreign);
    let cost = Action::ChooseAdditionalCost {
        object: game.object_ref(zombie),
    };
    act(&mut game, cost);
    finish_price(&mut game);
    assert!(game.object_view(zombie).tapped);
    settle(&mut game);
    assert_eq!(game.object_view(top).zone, Zone::Graveyard);
}

#[test]
fn gate_draw_discard_and_exact_gift_search_share_the_real_threshold() {
    let mut game = scenario(P);
    let gate = put(&mut game, P, "Gate to the Afterlife", Zone::Battlefield);
    for _ in 0..5 {
        put(&mut game, P, "Grizzly Bears", Zone::Graveyard);
    }
    let creature = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let gift = put(&mut game, P, "God-Pharaoh's Gift", Zone::Hand);
    let spare = put(&mut game, P, "Hill Giant", Zone::Hand);
    let shock = put(&mut game, P, "Shock", Zone::Hand);
    let top = game.top_library_card(P).unwrap();
    reject(&mut game, ability(gate, 0));
    cast(&mut game, shock, Some(Target::Card(creature)));
    pass(&mut game);
    pass(&mut game);
    assert_eq!(game.state.players[P.index()].life, 21);
    let mut declining = game.clone();
    act(&mut declining, Action::ChooseOptional { accept: false });
    settle(&mut declining);
    assert_eq!(declining.top_library_card(P), Some(top));

    act(&mut game, Action::ChooseOptional { accept: true });
    act(&mut game, Action::Discard { card: spare });
    settle(&mut game);
    assert_eq!(game.object_view(top).zone, Zone::Hand);
    assert_eq!(game.object_view(spare).zone, Zone::Graveyard);
    activate(&mut game, gate, 0, None);
    assert_eq!(game.object_view(gate).zone, Zone::Graveyard);
    pass(&mut game);
    let library = game.state.players[P.index()].library.clone();
    act(
        &mut game,
        Action::ChooseGraveyardHandLibrarySearchZones {
            graveyard: false,
            hand: true,
            library: false,
        },
    );
    act(&mut game, Action::ChooseSearch { card: gift });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    settle(&mut game);
    assert!(game.on_battlefield(gift));
    assert_eq!(game.state.players[P.index()].library, library);
}
