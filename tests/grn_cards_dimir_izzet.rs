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
    activate_with_counters(game, card, ability, selected, Counters::default());
}

fn activate_with_counters(
    game: &mut Game,
    card: CardId,
    ability: u16,
    selected: Option<Target>,
    counter_payment: Counters,
) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment,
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

fn combat_hit(game: &mut Game, source: CardId, amount: i128) {
    game.apply_damage_batch(&[DamageEvent {
        source: game.damage_source(source),
        target: Target::Player(O),
        amount,
        combat: true,
        preventable: true,
    }]);
    game.state_based_actions();
    game.prepare_triggers();
}

#[test]
fn artful_takedown_keeps_the_other_printed_mode_after_one_target_leaves() {
    let mut game = scenario(P);
    let first = put(&mut game, O, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, O, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut game, P, "Artful Takedown", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, Action::ChooseMode { mode: 2 });
    target(&mut game, Target::Card(first));
    target(&mut game, Target::Card(second));
    finish_targets(&mut game);
    pay(&mut game);
    let mut both = game.clone();
    settle(&mut both);
    assert!(both.object_view(first).tapped);
    assert_eq!(both.object_view(second).zone, Zone::Graveyard);
    game.move_object(first, Zone::Hand);
    settle(&mut game);
    assert_eq!(game.object_view(second).zone, Zone::Graveyard);
}

#[test]
fn beacon_and_drake_count_only_owned_graveyard_and_face_up_exile_spells() {
    let mut game = scenario(P);
    put(&mut game, P, "Shock", Zone::Graveyard);
    put(&mut game, P, "Divination", Zone::Exile);
    let hidden = put(&mut game, P, "Opt", Zone::Exile);
    game.remember_face_down_exile(game.object_ref(hidden), 0, None);
    put(&mut game, O, "Shock", Zone::Exile);
    let drake = put(&mut game, P, "Crackling Drake", Zone::Hand);
    assert_eq!(stats(&game, drake), (2, 4));
    cast(&mut game, drake, None);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
    assert!(game.object_view(drake).keywords.contains(Keywords::FLYING));
    let giant = put(&mut game, O, "Hill Giant", Zone::Battlefield);
    let bolt = put(&mut game, P, "Beacon Bolt", Zone::Graveyard);
    let discard = put(&mut game, P, "Shock", Zone::Hand);
    jump(&mut game, bolt, Some(Target::Card(giant)), discard);
    settle(&mut game);
    assert_eq!(game.object_view(giant).zone, Zone::Graveyard);
    assert_eq!(game.object_view(bolt).zone, Zone::Exile);
    assert_eq!(stats(&game, drake), (4, 4));
}

#[test]
fn beamsplitter_mage_fixes_the_copys_target() {
    let mut game = scenario(P);
    let mage = put(&mut game, P, "Beamsplitter Mage", Zone::Battlefield);
    let other = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let shock = put(&mut game, P, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Card(mage)));
    pass_pair(&mut game);
    pick_object(&mut game, other);
    assert!(game.state.stack.last().unwrap().is_copy);
    assert_eq!(
        game.state.stack.last().unwrap().targets[0].target,
        Target::Card(other)
    );
    settle(&mut game);
    assert_eq!(game.object_view(other).damage, 2);
    assert_eq!(game.object_view(mage).zone, Zone::Graveyard);
}

#[test]
fn dimir_permanents_observe_real_surveil_and_its_turn_fact() {
    let mut game = scenario(P);
    let agent = put(&mut game, P, "Darkblade Agent", Zone::Battlefield);
    let bug = put(&mut game, P, "Dimir Spybug", Zone::Battlefield);
    let campaign = put(&mut game, P, "Disinformation Campaign", Zone::Hand);
    let discard = put(&mut game, O, "Island", Zone::Hand);
    cast(&mut game, campaign, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    act(&mut game, Action::Discard { card: discard });
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
    assert!(
        !game
            .object_view(agent)
            .keywords
            .contains(Keywords::DEATHTOUCH)
    );
    let sprite = put(&mut game, P, "Nightveil Sprite", Zone::Battlefield);
    attack(&mut game, sprite);
    pass_pair(&mut game);
    library_look(&mut game, P, 1, true);
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    settle(&mut game);
    assert_eq!(game.object_view(campaign).zone, Zone::Hand);
    assert_eq!(game.counter_count(bug, CounterKind::PlusOne), 1);
    assert!(
        game.object_view(bug)
            .keywords
            .contains(Keywords::FLYING.union(Keywords::MENACE))
    );
    assert!(
        game.object_view(agent)
            .keywords
            .contains(Keywords::DEATHTOUCH)
    );
    combat_hit(&mut game, agent, 2);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 2);
}

#[test]
fn etrata_counts_distinct_owned_hit_cards() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Etrata, the Silencer", Zone::Battlefield);
    let target_body = put(&mut game, O, "Grizzly Bears", Zone::Battlefield);
    let existing = put(&mut game, O, "Island", Zone::Exile);
    game.add_counter(existing, CounterKind::Hit, 5);
    let own = put(&mut game, P, "Island", Zone::Exile);
    game.add_counter(own, CounterKind::Hit, 1);
    let mut losing = game.clone();
    let third = put(&mut losing, O, "Forest", Zone::Exile);
    losing.add_counter(third, CounterKind::Hit, 1);
    for (game, outcome) in [(&mut game, None), (&mut losing, Some(Outcome::Winner(P)))] {
        combat_hit(game, source, 3);
        target(game, Target::Card(target_body));
        finish_targets(game);
        settle(game);
        assert_eq!(game.object_view(target_body).zone, Zone::Exile);
        assert_eq!(game.counter_count(target_body, CounterKind::Hit), 1);
        assert_eq!(game.outcome(), outcome);
        if outcome.is_none() {
            assert_eq!(game.object_view(source).zone, Zone::Library);
        }
    }
}

#[test]
fn fireminds_research_and_electromancer_apply_to_real_casts() {
    let mut game = scenario(P);
    let research = put(&mut game, P, "Firemind's Research", Zone::Battlefield);
    put(&mut game, P, "Goblin Electromancer", Zone::Battlefield);
    let spell = put(&mut game, P, "Divination", Zone::Hand);
    game.state.players[P.index()].mana = [0, 1, 0, 0, 0, 1];
    cast(&mut game, spell, None);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].mana, [0; 6]);
    assert_eq!(game.counter_count(research, CounterKind::Charge), 1);
    game.add_counter(research, CounterKind::Charge, 6);
    game.state.players[P.index()].mana = [0, 2, 0, 2, 0, 2];
    activate_with_counters(
        &mut game,
        research,
        0,
        None,
        Counters::of(CounterKind::Charge, 2),
    );
    settle(&mut game);
    assert_eq!(game.counter_count(research, CounterKind::Charge), 5);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 3);
    activate_with_counters(
        &mut game,
        research,
        1,
        Some(Target::Player(O)),
        Counters::of(CounterKind::Charge, 5),
    );
    settle(&mut game);
    assert_eq!(game.counter_count(research, CounterKind::Charge), 0);
    assert_eq!(game.state.players[O.index()].life, 15);
}

#[test]
fn guildmages_offer_both_printed_activations() {
    let mut game = scenario(P);
    let house = put(&mut game, P, "House Guildmage", Zone::Battlefield);
    let league = put(&mut game, P, "League Guildmage", Zone::Battlefield);
    let victim = put(&mut game, O, "Hill Giant", Zone::Battlefield);
    let bolt = put(&mut game, P, "Shock", Zone::Hand);
    activate(&mut game, house, 0, Some(Target::Card(victim)));
    settle(&mut game);
    assert!(!game.object_view(victim).tapped);
    let mut look = game.clone();
    look.state.objects[house as usize].tapped = false;
    activate(&mut look, house, 1, None);
    pass_pair(&mut look);
    library_look(&mut look, P, 2, true);
    let mut draw = game.clone();
    activate(&mut draw, league, 0, None);
    settle(&mut draw);
    assert_eq!(draw.state.players[P.index()].cards_drawn_this_turn, 1);
    cast(&mut game, bolt, Some(Target::Player(O)));
    act(
        &mut game,
        Action::AnnounceActivate {
            card: league,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    act(&mut game, Action::ChooseX { value: 1 });
    target(&mut game, Target::Spell(bolt));
    finish_targets(&mut game);
    pay(&mut game);
    pass_pair(&mut game);
    if game.legal_actions().contains(&Action::FinishStackTargets) {
        act(&mut game, Action::FinishStackTargets);
    }
    settle(&mut game);
    assert_eq!(game.state.players[O.index()].life, 16);
}

#[test]
fn hypothesizzle_draws_and_discard_creates_a_separate_damage_trigger() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Hypothesizzle", Zone::Hand);
    let discard = put(&mut game, P, "Shock", Zone::Library);
    let target_body = put(&mut game, O, "Hill Giant", Zone::Battlefield);
    cast(&mut game, spell, None);
    pass_pair(&mut game);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 2);
    let object = game.object_ref(discard);
    act(
        &mut game,
        Action::ChooseHandCard {
            object: Some(object),
        },
    );
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
    target(&mut game, Target::Card(target_body));
    finish_targets(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(target_body).zone, Zone::Graveyard);
}

#[test]
fn ionize_damages_the_controller_even_if_the_spell_cannot_be_countered() {
    let mut game = scenario(O);
    let missile = put(&mut game, O, "Heated Debate", Zone::Hand);
    let body = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let ionize = put(&mut game, P, "Ionize", Zone::Hand);
    cast(&mut game, missile, Some(Target::Card(body)));
    act(&mut game, Action::Pass);
    cast(&mut game, ionize, Some(Target::Spell(missile)));
    pass_pair(&mut game);
    assert_eq!(game.object_view(missile).zone, Zone::Stack);
    assert_eq!(game.state.players[O.index()].life, 18);
}

#[test]
fn lazav_keeps_its_name_and_repeatedly_copies_a_graveyard_creature() {
    let mut game = scenario(P);
    let lazav = put(&mut game, P, "Lazav, the Multifarious", Zone::Hand);
    let first = put(&mut game, P, "Llanowar Elves", Zone::Graveyard);
    let second = put(&mut game, P, "Hill Giant", Zone::Graveyard);
    cast(&mut game, lazav, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    library_look(&mut game, P, 1, true);
    let exact = game.object_ref(lazav);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: lazav,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    for (value, blueprint, body) in [(1, first, (1, 1)), (4, second, (3, 3))] {
        if value == 4 {
            act(
                &mut game,
                Action::AnnounceRetainedCopyAbility { source: exact },
            );
        }
        act(&mut game, Action::ChooseX { value });
        target(&mut game, Target::Card(blueprint));
        pay(&mut game);
        settle(&mut game);
        assert_eq!(stats(&game, lazav), body);
        assert_eq!(game.object_ref(lazav), exact);
        assert_eq!(game.object_view(lazav).name(), "Lazav, the Multifarious");
        assert!(game.object_view(lazav).is_legendary());
    }
}

#[test]
fn mnemonic_betrayal_casts_spells_and_returns_untouched_cards() {
    let mut game = scenario(P);
    let betrayal = put(&mut game, P, "Mnemonic Betrayal", Zone::Hand);
    let shock = put(&mut game, O, "Shock", Zone::Graveyard);
    let land = put(&mut game, O, "Forest", Zone::Graveyard);
    cast(&mut game, betrayal, None);
    settle(&mut game);
    assert_eq!(game.object_view(betrayal).zone, Zone::Exile);
    reject(&mut game, Action::PlayLand { card: land });
    game.state.players[P.index()].mana = [0, 0, 0, 0, 0, 1];
    act(&mut game, Action::AnnounceExile { card: shock });
    target(&mut game, Target::Player(O));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[O.index()].life, 18);
    game.begin_step(Step::End);
    game.give_priority();
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Graveyard);
    assert_eq!(game.object_view(betrayal).zone, Zone::Exile);
}

#[test]
fn nightveil_predator_rejects_opposing_targets() {
    let mut game = scenario(P);
    let predator = put(&mut game, P, "Nightveil Predator", Zone::Hand);
    let shock = put(&mut game, O, "Shock", Zone::Hand);
    cast(&mut game, predator, None);
    settle(&mut game);
    assert_eq!(stats(&game, predator), (3, 3));
    assert!(
        game.object_view(predator).keywords.contains(
            Keywords::FLYING
                .union(Keywords::DEATHTOUCH)
                .union(Keywords::HEXPROOF)
        )
    );
    act(&mut game, Action::Pass);
    act(&mut game, Action::AnnounceCast { card: shock });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(predator),
        },
    );
}

#[test]
fn niv_mizzet_responds_to_cast_and_draw_as_separate_events() {
    let mut game = scenario(P);
    let niv = put(&mut game, P, "Niv-Mizzet, Parun", Zone::Hand);
    let counter = put(&mut game, O, "Cancel", Zone::Hand);
    cast(&mut game, niv, None);
    act(&mut game, Action::Pass);
    cast(&mut game, counter, Some(Target::Spell(niv)));
    settle(&mut game);
    assert_eq!(stats(&game, niv), (5, 5));
    assert!(game.object_view(niv).keywords.contains(Keywords::FLYING));
    let shock = put(&mut game, O, "Shock", Zone::Hand);
    act(&mut game, Action::Pass);
    cast(&mut game, shock, Some(Target::Player(P)));
    pass_pair(&mut game);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
    target(&mut game, Target::Player(O));
    finish_targets(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[O.index()].life, 19);
    assert_eq!(game.state.players[P.index()].life, 18);
}

#[test]
fn notion_rain_and_whisper_agent_resolve_their_printed_surveil() {
    let mut game = scenario(P);
    let rain = put(&mut game, P, "Notion Rain", Zone::Hand);
    let agent = put(&mut game, P, "Whisper Agent", Zone::Hand);
    cast(&mut game, rain, None);
    pass_pair(&mut game);
    let looked = library_look(&mut game, P, 2, true);
    assert_eq!(game.object_view(looked[1]).zone, Zone::Hand);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 2);
    assert_eq!(game.state.players[P.index()].life, 18);
    game.state.active = O;
    game.state.priority = P;
    game.state.players[P.index()].mana = [0, 0, 2, 0, 0, 1];
    act(&mut game, Action::AnnounceCast { card: agent });
    if matches!(game.state.pending, Pending::SpellCost { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::ChooseSpellCost { .. })
        });
    }
    pay(&mut game);
    pass_pair(&mut game);
    pass_pair(&mut game);
    library_look(&mut game, P, 1, false);
    assert_eq!(stats(&game, agent), (3, 2));
}

#[test]
fn sonic_assault_damages_the_current_controller_even_if_already_tapped() {
    let mut game = scenario(P);
    let victim = put(&mut game, O, "Hill Giant", Zone::Battlefield);
    game.state.objects[victim as usize].tapped = true;
    let assault = put(&mut game, P, "Sonic Assault", Zone::Graveyard);
    let discard = put(&mut game, P, "Forest", Zone::Hand);
    jump(&mut game, assault, Some(Target::Card(victim)), discard);
    settle(&mut game);
    assert_eq!(game.state.players[O.index()].life, 18);
    assert_eq!(game.object_view(assault).zone, Zone::Exile);
}

#[test]
fn thief_of_sanity_keeps_the_look_and_cast_permission_private() {
    let mut game = scenario(P);
    let thief = put(&mut game, P, "Thief of Sanity", Zone::Battlefield);
    let picked = put(&mut game, O, "Shock", Zone::Library);
    let buries = [
        put(&mut game, O, "Island", Zone::Library),
        put(&mut game, O, "Divination", Zone::Library),
    ];
    combat_hit(&mut game, thief, 2);
    pass_pair(&mut game);
    assert_eq!(
        game.observe(P).library_selection.unwrap().remaining.len(),
        3
    );
    assert!(game.observe(O).library_selection.is_none());
    act(&mut game, Action::SelectLibrary { card: picked });
    act(&mut game, Action::FinishLibrarySelection);
    assert!(
        buries
            .into_iter()
            .all(|id| game.object_view(id).zone == Zone::Graveyard)
    );
    assert!(!game.can_view_hideaway(O, game.object_ref(picked)));
    assert!(game.can_view_hideaway(P, game.object_ref(picked)));
    game.move_object(thief, Zone::Graveyard);
    assert!(
        game.legal_actions()
            .contains(&Action::AnnounceExile { card: picked })
    );
}

#[test]
fn thought_erasure_reveals_then_discards_only_a_nonland() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Thought Erasure", Zone::Hand);
    let land = put(&mut game, O, "Forest", Zone::Hand);
    let held = put(&mut game, O, "Shock", Zone::Hand);
    cast(&mut game, spell, Some(Target::Player(O)));
    pass_pair(&mut game);
    let land_ref = game.object_ref(land);
    assert!(game.observe(P).known_hand.contains(&land_ref));
    reject(
        &mut game,
        Action::ChooseRevealedDiscard { object: land_ref },
    );
    let object = game.object_ref(held);
    act(&mut game, Action::ChooseRevealedDiscard { object });
    library_look(&mut game, P, 1, true);
    assert_eq!(game.object_view(held).zone, Zone::Graveyard);
}

#[test]
fn unmoored_ego_exiles_exact_named_cards_and_replaces_hand_cards() {
    let mut game = scenario(P);
    let ego = put(&mut game, P, "Unmoored Ego", Zone::Hand);
    let cards = [
        put(&mut game, O, "Plains", Zone::Graveyard),
        put(&mut game, O, "Plains", Zone::Hand),
        put(&mut game, O, "Plains", Zone::Library),
    ];
    cast(&mut game, ego, Some(Target::Player(O)));
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::CardName(
                rustmage_core::CardName::from_name("Plains").unwrap(),
            ),
        },
    );
    for card in cards {
        let object = game.object_ref(card);
        act(&mut game, Action::SelectResolutionExile { object });
    }
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    assert_eq!(game.state.players[O.index()].cards_drawn_this_turn, 1);
    assert!(
        cards
            .into_iter()
            .all(|id| game.object_view(id).zone == Zone::Exile)
    );
}

#[test]
fn wee_dragonauts_grows_for_real_spells_from_its_controller() {
    let mut game = scenario(P);
    let dragonauts = put(&mut game, P, "Wee Dragonauts", Zone::Battlefield);
    let shock = put(&mut game, P, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Player(O)));
    settle(&mut game);
    assert_eq!(stats(&game, dragonauts), (3, 3));
    assert!(
        game.object_view(dragonauts)
            .keywords
            .contains(Keywords::FLYING)
    );
    let other = put(&mut game, O, "Shock", Zone::Hand);
    act(&mut game, Action::Pass);
    cast(&mut game, other, Some(Target::Player(P)));
    settle(&mut game);
    assert_eq!(stats(&game, dragonauts), (3, 3));
}

#[test]
fn ral_support_cards_find_or_check_the_printed_planeswalker() {
    let mut game = scenario(P);
    let dispersal = put(&mut game, P, "Ral's Dispersal", Zone::Hand);
    let caller = put(&mut game, P, "Ral, Caller of Storms", Zone::Graveyard);
    let viceroy = put(&mut game, P, "Ral, Izzet Viceroy", Zone::Graveyard);
    let creature = put(&mut game, O, "Bear Cub", Zone::Battlefield);
    let staticaster = put(&mut game, P, "Ral's Staticaster", Zone::Battlefield);
    cast(&mut game, dispersal, Some(Target::Card(creature)));
    pass_pair(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Hand);
    act(&mut game, Action::ChooseOptional { accept: true });
    act(
        &mut game,
        Action::ChooseSearchZones {
            library: false,
            graveyard: true,
        },
    );
    reject(&mut game, Action::ChooseSearch { card: viceroy });
    act(&mut game, Action::ChooseSearch { card: caller });
    act(&mut game, Action::FinishSearch);
    assert_eq!(game.object_view(caller).zone, Zone::Hand);
    let mut without = game.clone();
    attack(&mut without, staticaster);
    assert!(without.state.stack.is_empty());
    cast(&mut game, caller, None);
    settle(&mut game);
    put(&mut game, P, "Island", Zone::Hand);
    put(&mut game, P, "Forest", Zone::Hand);
    attack(&mut game, staticaster);
    settle(&mut game);
    assert_eq!(stats(&game, staticaster), (5, 3));
    assert!(
        game.object_view(staticaster)
            .keywords
            .contains(Keywords::TRAMPLE)
    );
}

#[test]
fn ral_planeswalkers_resolve_each_printed_loyalty_ability() {
    let mut caller = scenario(P);
    let walker = put(&mut caller, P, "Ral, Caller of Storms", Zone::Hand);
    let victim = put(&mut caller, O, "Hill Giant", Zone::Battlefield);
    cast(&mut caller, walker, None);
    settle(&mut caller);
    assert_eq!(caller.counter_count(walker, CounterKind::Loyalty), 4);
    let mut draw = caller.clone();
    activate(&mut draw, walker, 0, None);
    settle(&mut draw);
    assert_eq!(draw.state.players[P.index()].cards_drawn_this_turn, 1);
    let mut damage = caller.clone();
    act(
        &mut damage,
        Action::AnnounceActivate {
            card: walker,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    target(&mut damage, Target::Player(O));
    target(&mut damage, Target::Card(victim));
    finish_targets(&mut damage);
    act(&mut damage, Action::AllocateTargetAmount { amount: 1 });
    act(&mut damage, Action::AllocateTargetAmount { amount: 2 });
    pay(&mut damage);
    settle(&mut damage);
    assert_eq!(damage.state.players[O.index()].life, 19);
    assert_eq!(damage.object_view(victim).damage, 2);
    caller.set_counters(walker, Counters::of(CounterKind::Loyalty, 8));
    activate(&mut caller, walker, 2, None);
    settle(&mut caller);
    assert_eq!(caller.state.players[P.index()].cards_drawn_this_turn, 7);
    assert_eq!(caller.object_view(victim).zone, Zone::Graveyard);

    let mut viceroy = scenario(P);
    let walker = put(&mut viceroy, P, "Ral, Izzet Viceroy", Zone::Hand);
    let victim = put(&mut viceroy, O, "Bear Cub", Zone::Battlefield);
    let top = put(&mut viceroy, P, "Mountain", Zone::Library);
    let shock = put(&mut viceroy, P, "Shock", Zone::Hand);
    put(&mut viceroy, P, "Shock", Zone::Graveyard);
    put(&mut viceroy, P, "Opt", Zone::Exile);
    cast(&mut viceroy, walker, None);
    settle(&mut viceroy);
    assert_eq!(viceroy.counter_count(walker, CounterKind::Loyalty), 5);
    let mut select = viceroy.clone();
    activate(&mut select, walker, 0, None);
    pass_pair(&mut select);
    let remaining = select.observe(P).library_selection.unwrap().remaining;
    assert_eq!(remaining.len(), 2);
    assert!(select.observe(O).library_selection.is_none());
    act(&mut select, Action::SelectLibrary { card: top });
    act(&mut select, Action::FinishLibrarySelection);
    assert_eq!(select.object_view(top).zone, Zone::Hand);
    assert_eq!(select.object_view(remaining[1].id).zone, Zone::Graveyard);
    let mut damage = viceroy.clone();
    activate(&mut damage, walker, 1, Some(Target::Card(victim)));
    settle(&mut damage);
    assert_eq!(damage.object_view(victim).zone, Zone::Graveyard);
    viceroy.set_counters(walker, Counters::of(CounterKind::Loyalty, 8));
    activate(&mut viceroy, walker, 2, None);
    settle(&mut viceroy);
    assert_eq!(viceroy.object_view(walker).zone, Zone::Graveyard);
    cast(&mut viceroy, shock, Some(Target::Player(O)));
    target(&mut viceroy, Target::Player(O));
    finish_targets(&mut viceroy);
    settle(&mut viceroy);
    assert_eq!(viceroy.state.players[O.index()].life, 14);
    assert_eq!(viceroy.state.players[P.index()].cards_drawn_this_turn, 2);
}

fn begin_split(game: &mut Game, spell: CardId, half: SplitHalf) {
    act(
        game,
        Action::AnnounceSplit {
            card: spell,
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
}

#[test]
fn split_faces_use_exact_costs_and_independent_programs() {
    let mut game = scenario(P);
    let split = put(&mut game, P, "Connive // Concoct", Zone::Hand);
    let borrowed = put(&mut game, O, "Bear Cub", Zone::Battlefield);
    let buried = put(&mut game, P, "Grizzly Bears", Zone::Library);
    let mut left = game.clone();
    left.state.players[P.index()].mana = [0, 0, 2, 0, 0, 2];
    begin_split(&mut left, split, SplitHalf::Left);
    target(&mut left, Target::Card(borrowed));
    pay(&mut left);
    settle(&mut left);
    assert_eq!(left.object_view(borrowed).controller, P);
    begin_split(&mut game, split, SplitHalf::Right);
    pay(&mut game);
    pass_pair(&mut game);
    assert_eq!(library_look(&mut game, P, 3, true)[0], buried);
    let object = game.object_ref(buried);
    act(&mut game, Action::SelectGraveyardReturn { object });
    assert_eq!(game.object_view(buried).zone, Zone::Battlefield);
    assert_eq!(game.object_view(split).name(), "Connive // Concoct");

    let mut game = scenario(P);
    let split = put(&mut game, P, "Discovery // Dispersal", Zone::Hand);
    let giant = put(&mut game, O, "Hill Giant", Zone::Battlefield);
    let discard = put(&mut game, O, "Forest", Zone::Hand);
    let mut left = game.clone();
    left.state.players[P.index()].mana = [0, 0, 1, 0, 0, 1];
    begin_split(&mut left, split, SplitHalf::Left);
    pay(&mut left);
    pass_pair(&mut left);
    let looked = library_look(&mut left, P, 2, true);
    assert_eq!(left.object_view(looked[1]).zone, Zone::Hand);
    begin_split(&mut game, split, SplitHalf::Right);
    pay(&mut game);
    pass_pair(&mut game);
    pick_object(&mut game, giant);
    act(&mut game, Action::Discard { card: discard });
    assert_eq!(game.object_view(giant).zone, Zone::Hand);
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);

    let mut game = scenario(P);
    let split = put(&mut game, P, "Expansion // Explosion", Zone::Hand);
    let spell = put(&mut game, P, "Divination", Zone::Hand);
    let mut left = game.clone();
    cast(&mut left, spell, None);
    begin_split(&mut left, split, SplitHalf::Left);
    target(&mut left, Target::Spell(spell));
    pay(&mut left);
    pass_pair(&mut left);
    if left.legal_actions().contains(&Action::FinishStackTargets) {
        act(&mut left, Action::FinishStackTargets);
    }
    settle(&mut left);
    assert_eq!(left.state.players[P.index()].cards_drawn_this_turn, 4);
    begin_split(&mut game, split, SplitHalf::Right);
    act(&mut game, Action::ChooseX { value: 2 });
    target(&mut game, Target::Player(O));
    target(&mut game, Target::Player(P));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[O.index()].life, 18);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 2);

    let mut game = scenario(P);
    let split = put(&mut game, P, "Invert // Invent", Zone::Hand);
    let wall = put(&mut game, O, "Wall of Mist", Zone::Battlefield);
    let instant = put(&mut game, P, "Shock", Zone::Library);
    let sorcery = put(&mut game, P, "Divination", Zone::Library);
    let mut left = game.clone();
    begin_split(&mut left, split, SplitHalf::Left);
    target(&mut left, Target::Card(wall));
    finish_targets(&mut left);
    pay(&mut left);
    settle(&mut left);
    assert_eq!(left.object_view(wall).zone, Zone::Graveyard);
    begin_split(&mut game, split, SplitHalf::Right);
    pay(&mut game);
    pass_pair(&mut game);
    act(&mut game, Action::ChooseSearch { card: instant });
    act(&mut game, Action::ChooseSearch { card: sorcery });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    assert_eq!(game.object_view(instant).zone, Zone::Hand);
    assert_eq!(game.object_view(sorcery).zone, Zone::Hand);
}
