//! Actual Guilds of Ravnica blue, Dimir, and Izzet card outcomes.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const O: Player = Player::P1;

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn finish_targets(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
}

fn activate(game: &mut Game, card: CardId, ability: u16, selected: Option<Target>) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
    if let Some(selected) = selected {
        target(game, selected);
    }
    finish_targets(game);
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn pick_object(game: &mut Game, card: CardId) {
    let object = game.object_ref(card);
    act(game, Action::ChooseEffectObject { object });
}

fn library_look(game: &mut Game, player: Player, expected: usize, bury_first: bool) -> Vec<CardId> {
    let choice = game.observe(player).library_choice.unwrap();
    assert!(choice.surveil);
    assert_eq!(choice.remaining.len(), expected);
    assert!(game.observe(player.other()).library_choice.is_none());
    let cards = choice
        .remaining
        .iter()
        .map(|object| object.id)
        .collect::<Vec<_>>();
    for (i, &card) in cards.iter().enumerate() {
        let destination = if i == 0 && bury_first {
            LibraryDestination::Graveyard
        } else {
            LibraryDestination::Top
        };
        act(game, Action::ArrangeLibrary { card, destination });
    }
    if bury_first {
        assert_eq!(game.object_view(cards[0]).zone, Zone::Graveyard);
    }
    cards
}

fn start_attack(game: &mut Game) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
}

fn attack(game: &mut Game, card: CardId) {
    start_attack(game);
    act(game, Action::Attack { card });
    act(game, Action::FinishAttackers);
}

fn jump(game: &mut Game, spell: CardId, chosen: Option<Target>, discard: CardId) {
    let object = game.object_ref(spell);
    act(
        game,
        Action::AnnounceJumpStart {
            object,
            face: CastFace::Normal,
            method: CastMethod::Normal,
            flash_surcharge: false,
        },
    );
    if let Some(chosen) = chosen {
        target(game, chosen);
    }
    for _ in 0..16 {
        if game.state.pending == Pending::Priority {
            return;
        }
        let discard = game.object_ref(discard);
        choose(game, |action| {
            matches!(action, Action::ChooseAdditionalCost { object } if *object == discard)
                || matches!(
                    action,
                    Action::PayCosts { .. }
                        | Action::FinishTargets
                        | Action::BeginOrderedCosts
                        | Action::ChooseCastCost { .. }
                        | Action::ChooseSpellCost { .. }
                )
        });
    }
    panic!("jump-start did not reach priority");
}

#[test]
fn printed_jump_start_pays_discard_and_exiles() {
    for (name, draws) in [
        ("Chemister's Insight", 2),
        ("Radical Idea", 1),
        ("Maximize Altitude", 0),
        ("Quasiduplicate", 0),
    ] {
        let mut game = scenario(P);
        let source = put(&mut game, P, name, Zone::Graveyard);
        let victim = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
        let action = Action::AnnounceJumpStart {
            object: game.object_ref(source),
            face: CastFace::Normal,
            method: CastMethod::Normal,
            flash_surcharge: false,
        };
        reject(&mut game, action.clone());
        let discard = put(&mut game, P, "Island", Zone::Hand);
        assert!(game.legal_actions().contains(&action), "{name}");
        let opponent = put(&mut game, O, "Grizzly Bears", Zone::Battlefield);
        let next = game.state.objects.len() as CardId;
        let chosen = (draws == 0).then_some(Target::Card(victim));
        jump(&mut game, source, chosen, discard);
        settle(&mut game);
        assert_eq!(game.object_view(discard).zone, Zone::Graveyard, "{name}");
        assert_eq!(game.object_view(source).zone, Zone::Exile, "{name}");
        assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, draws);
        match name {
            "Maximize Altitude" => {
                assert_eq!(stats(&game, victim), (3, 3));
                assert!(game.object_view(victim).keywords.contains(Keywords::FLYING));
                assert_eq!(stats(&game, opponent), (2, 2));
            }
            "Quasiduplicate" => {
                assert!(game.object_view(next).is_token());
                assert_eq!(game.object_view(next).name(), "Grizzly Bears");
            }
            _ => {}
        }
    }
}

#[test]
fn surveil_creatures_use_their_printed_events() {
    for (name, body, event, amount, flying) in [
        ("Dimir Informant", (1, 4), 0, 2, false),
        ("Watcher in the Mist", (3, 4), 0, 2, true),
        ("Citywatch Sphinx", (5, 4), 1, 2, true),
        ("Nightveil Sprite", (1, 2), 2, 1, true),
    ] {
        let mut game = scenario(P);
        let source = put(
            &mut game,
            P,
            name,
            if event == 0 {
                Zone::Hand
            } else {
                Zone::Battlefield
            },
        );
        match event {
            0 => {
                cast(&mut game, source, None);
                pass_pair(&mut game);
            }
            1 => {
                assert_eq!(stats(&game, source), body);
                assert!(game.object_view(source).keywords.contains(Keywords::FLYING));
                game.move_object(source, Zone::Graveyard);
                game.prepare_triggers();
            }
            _ => attack(&mut game, source),
        }
        if event != 1 {
            assert_eq!(stats(&game, source), body);
            assert_eq!(
                game.object_view(source).keywords.contains(Keywords::FLYING),
                flying
            );
        }
        pass_pair(&mut game);
        library_look(&mut game, P, amount, true);
        assert!(game.observe(O).players[P.index()].surveilled_this_turn);
    }
}

#[test]
fn targeted_spells_preserve_their_surveil_and_other_effect() {
    for (name, amount) in [
        ("Dazzling Lights", 2),
        ("Unexplained Disappearance", 1),
        ("Sinister Sabotage", 1),
    ] {
        let mut game = scenario(P);
        let creature = put(&mut game, O, "Hill Giant", Zone::Battlefield);
        let spell = put(&mut game, P, name, Zone::Hand);
        let chosen = if name == "Sinister Sabotage" {
            let opt = put(&mut game, P, "Opt", Zone::Hand);
            cast(&mut game, opt, None);
            Target::Spell(opt)
        } else {
            Target::Card(creature)
        };
        cast(&mut game, spell, Some(chosen));
        pass_pair(&mut game);
        library_look(&mut game, P, amount, true);
        match name {
            "Dazzling Lights" => assert_eq!(stats(&game, creature), (0, 3)),
            "Unexplained Disappearance" => assert_eq!(game.object_view(creature).zone, Zone::Hand),
            _ => {
                if let Target::Spell(opt) = chosen {
                    assert_eq!(game.object_view(opt).zone, Zone::Graveyard);
                }
            }
        }
    }
}

#[test]
fn dream_eater_targets_after_the_private_look() {
    let mut game = scenario(O);
    let wizard = put(&mut game, P, "Dream Eater", Zone::Hand);
    let opponent = put(&mut game, O, "Grizzly Bears", Zone::Battlefield);
    let land = put(&mut game, O, "Island", Zone::Battlefield);
    act(&mut game, Action::Pass);
    cast(&mut game, wizard, None);
    pass_pair(&mut game);
    assert_eq!(stats(&game, wizard), (4, 3));
    assert!(game.object_view(wizard).keywords.contains(Keywords::FLYING));
    pass_pair(&mut game);
    library_look(&mut game, P, 4, true);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    target(&mut game, Target::Card(opponent));
    finish_targets(&mut game);
    pass_pair(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.object_view(opponent).zone, Zone::Hand);
}

#[test]
fn drowned_secrets_watches_the_cast_color() {
    let mut game = scenario(P);
    put(&mut game, P, "Drowned Secrets", Zone::Battlefield);
    let opt = put(&mut game, P, "Opt", Zone::Hand);
    let shock = put(&mut game, P, "Shock", Zone::Hand);
    let before = game.state.players[O.index()].library.len();
    cast(&mut game, shock, Some(Target::Player(O)));
    assert_eq!(game.state.stack.len(), 1);
    settle(&mut game);
    cast(&mut game, opt, None);
    target(&mut game, Target::Player(O));
    finish_targets(&mut game);
    pass_pair(&mut game);
    assert_eq!(game.state.players[O.index()].library.len(), before - 2);
    assert_eq!(game.object_view(opt).zone, Zone::Stack);
}

#[test]
fn enhanced_surveillance_changes_one_look_and_exiles_as_cost() {
    let mut game = scenario(P);
    let enchantment = put(&mut game, P, "Enhanced Surveillance", Zone::Battlefield);
    let informant = put(&mut game, P, "Dimir Informant", Zone::Hand);
    cast(&mut game, informant, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    assert_eq!(
        game.observe(P).surveil_increase.unwrap().source,
        game.object_ref(enchantment)
    );
    assert!(game.observe(P).library_choice.is_none());
    act(&mut game, Action::ChooseOptional { accept: true });
    let buried = library_look(&mut game, P, 4, true)[0];
    activate(&mut game, enchantment, 0, None);
    assert_eq!(game.object_view(enchantment).zone, Zone::Exile);
    settle(&mut game);
    assert_eq!(game.object_view(buried).zone, Zone::Library);
}

#[test]
fn guild_summit_counts_gates_tapped_and_entered() {
    let mut game = scenario(P);
    let gate = put(&mut game, P, "Izzet Guildgate", Zone::Battlefield);
    let other = put(&mut game, O, "Izzet Guildgate", Zone::Battlefield);
    let new = put(&mut game, P, "Dimir Guildgate", Zone::Hand);
    let summit = put(&mut game, P, "Guild Summit", Zone::Hand);
    cast(&mut game, summit, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    let object = game.object_ref(other);
    reject(&mut game, Action::ChooseEffectObject { object });
    pick_object(&mut game, gate);
    if game.legal_actions().contains(&Action::FinishEffectChoice) {
        act(&mut game, Action::FinishEffectChoice);
    }
    assert!(game.object_view(gate).tapped);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
    act(&mut game, Action::PlayLand { card: new });
    settle(&mut game);
    assert!(game.object_view(new).tapped);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 2);
}

#[test]
fn live_cast_history_changes_flying_and_defender_permission() {
    let mut game = scenario(P);
    let frog = put(&mut game, P, "Leapfrog", Zone::Battlefield);
    let cyclops = put(&mut game, P, "Piston-Fist Cyclops", Zone::Battlefield);
    let shock = put(&mut game, P, "Shock", Zone::Hand);
    assert!(!game.object_view(frog).keywords.contains(Keywords::FLYING));
    let mut before = game.clone();
    start_attack(&mut before);
    reject(&mut before, Action::Attack { card: cyclops });
    cast(&mut game, shock, Some(Target::Player(O)));
    settle(&mut game);
    assert!(game.object_view(frog).keywords.contains(Keywords::FLYING));
    assert!(
        game.object_view(cyclops)
            .keywords
            .contains(Keywords::DEFENDER)
    );
    start_attack(&mut game);
    act(&mut game, Action::Attack { card: cyclops });
}

#[test]
fn mission_briefing_grants_the_surveilled_spell() {
    let mut game = scenario(P);
    let shock = put(&mut game, P, "Shock", Zone::Library);
    let mission = put(&mut game, P, "Mission Briefing", Zone::Hand);
    cast(&mut game, mission, None);
    pass_pair(&mut game);
    assert_eq!(library_look(&mut game, P, 2, true)[0], shock);
    pick_object(&mut game, shock);
    let object = game.object_ref(shock);
    let permission = game.observe(P).paid_graveyard_cast_permissions[0];
    assert_eq!(permission.exact_card, Some(object));
    act(
        &mut game,
        Action::AnnounceGraveyardPaid {
            object,
            permission: permission.id,
            face: CastFace::Normal,
            method: CastMethod::Normal,
            flash_surcharge: false,
        },
    );
    target(&mut game, Target::Player(O));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(shock).zone, Zone::Exile);
    assert_eq!(game.state.players[O.index()].life, 18);
}

#[test]
fn murmuring_mystic_creates_the_printed_bird_illusion() {
    let mut game = scenario(P);
    let mystic = put(&mut game, P, "Murmuring Mystic", Zone::Battlefield);
    let shock = put(&mut game, P, "Shock", Zone::Hand);
    let token = game.state.objects.len() as CardId;
    cast(&mut game, shock, Some(Target::Player(O)));
    pass_pair(&mut game);
    let bird = game.object_view(token);
    assert!(bird.is_token());
    assert!(bird.has_subtype("Bird") && bird.has_subtype("Illusion"));
    assert_eq!(bird.colors, 2);
    assert!(bird.keywords.contains(Keywords::FLYING));
    assert_eq!(stats(&game, token), (1, 1));
    assert_eq!(stats(&game, mystic), (1, 5));
}

#[test]
fn muse_drake_and_wall_of_mist_use_their_own_combat_values() {
    let mut game = scenario(P);
    let drake = put(&mut game, P, "Muse Drake", Zone::Hand);
    let wall = put(&mut game, P, "Wall of Mist", Zone::Hand);
    cast(&mut game, drake, None);
    settle(&mut game);
    cast(&mut game, wall, None);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
    assert_eq!(stats(&game, drake), (1, 3));
    assert!(game.object_view(drake).keywords.contains(Keywords::FLYING));
    assert_eq!(stats(&game, wall), (0, 5));
    assert!(game.object_view(wall).keywords.contains(Keywords::DEFENDER));
}

#[test]
fn narcomoeba_returns_only_its_milled_incarnation() {
    let mut game = scenario(P);
    let phantom = put(&mut game, P, "Narcomoeba", Zone::Library);
    let informant = put(&mut game, P, "Dimir Informant", Zone::Hand);
    cast(&mut game, informant, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    library_look(&mut game, P, 2, true);
    pass_pair(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert_eq!(decline.object_view(phantom).zone, Zone::Graveyard);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.object_view(phantom).zone, Zone::Battlefield);
    assert!(
        game.object_view(phantom)
            .keywords
            .contains(Keywords::FLYING)
    );
}

#[test]
fn adepts_offer_a_free_spell_or_prevent_blocking() {
    let mut game = scenario(P);
    let omnispell = put(&mut game, P, "Omnispell Adept", Zone::Battlefield);
    let passwall = put(&mut game, P, "Passwall Adept", Zone::Battlefield);
    let divination = put(&mut game, P, "Divination", Zone::Hand);
    activate(&mut game, passwall, 0, Some(Target::Card(omnispell)));
    settle(&mut game);
    assert!(
        game.object_view(omnispell)
            .keywords
            .contains(Keywords::CANT_BE_BLOCKED)
    );
    activate(&mut game, omnispell, 0, None);
    assert!(game.object_view(omnispell).tapped);
    pass_pair(&mut game);
    let mana = game.state.players[P.index()].mana;
    let object = game.object_ref(divination);
    act(
        &mut game,
        Action::CastFreeDuringResolution {
            object,
            face: CastFace::Normal,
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
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 2);
    assert_eq!(game.state.players[P.index()].mana, mana);
}

#[test]
fn selective_snare_names_a_type_and_returns_x_creatures() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Selective Snare", Zone::Hand);
    let bears = [
        put(&mut game, P, "Bear Cub", Zone::Battlefield),
        put(&mut game, O, "Grizzly Bears", Zone::Battlefield),
    ];
    let giant = put(&mut game, O, "Hill Giant", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, Action::ChooseX { value: 2 });
    act(
        &mut game,
        Action::ChooseCreatureType {
            creature_type: CreatureType::from_name("Bear").unwrap(),
        },
    );
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(giant),
        },
    );
    for bear in bears {
        target(&mut game, Target::Card(bear));
    }
    finish_targets(&mut game);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(bears[0]).zone, Zone::Hand);
    assert_eq!(game.object_view(bears[1]).zone, Zone::Hand);
    assert_eq!(game.object_view(giant).zone, Zone::Battlefield);
}

#[test]
fn thoughtbound_phantasm_attacks_only_with_three_counters() {
    let mut game = scenario(P);
    let phantom = put(&mut game, P, "Thoughtbound Phantasm", Zone::Battlefield);
    game.add_counter(phantom, CounterKind::PlusOne, 2);
    let mut before = game.clone();
    start_attack(&mut before);
    reject(&mut before, Action::Attack { card: phantom });
    let informant = put(&mut game, P, "Dimir Informant", Zone::Hand);
    cast(&mut game, informant, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    library_look(&mut game, P, 2, false);
    settle(&mut game);
    assert_eq!(game.counter_count(phantom, CounterKind::PlusOne), 3);
    assert!(
        game.object_view(phantom)
            .keywords
            .contains(Keywords::DEFENDER)
    );
    attack(&mut game, phantom);
}

#[test]
fn vedalken_mesmerist_shrinks_a_creature_its_opponent_controls() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Vedalken Mesmerist", Zone::Battlefield);
    let opponent = put(&mut game, O, "Hill Giant", Zone::Battlefield);
    attack(&mut game, source);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(source),
        },
    );
    target(&mut game, Target::Card(opponent));
    finish_targets(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, opponent), (1, 3));
}
