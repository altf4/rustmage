//! WAR black/red spell targeting, combat restrictions, and token interactions.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn cast_named(game: &mut Game, name: &str, choice: Option<Target>) -> CardId {
    let spell = put(game, P, name, Zone::Hand);
    cast(game, spell, choice);
    spell
}

fn announce_card(game: &mut Game, name: &str) -> CardId {
    let card = put(game, P, name, Zone::Hand);
    act(game, Action::AnnounceCast { card });
    card
}

fn target(game: &mut Game, id: CardId) {
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(id),
        },
    );
}

fn pay_open(game: &mut Game) {
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn activate(game: &mut Game, card: CardId) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
}

fn finish_scry(game: &mut Game) {
    choose(game, |action| {
        matches!(
            action,
            Action::ArrangeLibrary {
                destination: LibraryDestination::Top,
                ..
            }
        )
    });
    settle(game);
}

fn begin_attacks(game: &mut Game) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
}

#[test]
fn bond_of_passion_targets_a_different_damage_recipient_and_returns_control_at_cleanup() {
    let mut game = scenario(P);
    let stolen = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let victim = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    game.state.objects[stolen as usize].tapped = true;
    announce_card(&mut game, "Bond of Passion");
    target(&mut game, stolen);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(stolen),
        },
    );
    target(&mut game, victim);
    pay_open(&mut game);
    settle(&mut game);
    let creature = game.object_view(stolen);
    assert_eq!(creature.controller, P);
    assert!(!creature.tapped);
    assert!(game.keywords(stolen).contains(Keywords::HASTE));
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    game.begin_step(Step::End);
    pass_pair(&mut game);
    assert_eq!(game.object_view(stolen).controller, Q);
}

#[test]
fn burning_prophet_grows_and_scries_once_for_a_noncreature_cast() {
    let mut game = scenario(P);
    let prophet = cast_named(&mut game, "Burning Prophet", None);
    settle(&mut game);
    cast_named(&mut game, "Bear Cub", None);
    assert_eq!(game.state.stack.len(), 1);
    settle(&mut game);
    let foe = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    cast_named(&mut game, "Shock", Some(Target::Card(foe)));
    assert_eq!(game.state.stack.len(), 2);
    pass_pair(&mut game);
    assert_eq!(stats(&game, prophet), (2, 3));
    finish_scry(&mut game);
}

#[test]
fn chainwhip_cyclops_removes_one_legal_blocker() {
    let mut game = scenario(P);
    let cyclops = put(&mut game, P, "Chainwhip Cyclops", Zone::Battlefield);
    let blocker = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let other = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    activate(&mut game, cyclops);
    target(&mut game, blocker);
    pay_open(&mut game);
    settle(&mut game);

    begin_attacks(&mut game);
    act(&mut game, Action::Attack { card: cyclops });
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::Block {
            attacker: cyclops,
            blocker,
        },
    );
    assert!(game.legal_actions().contains(&Action::Block {
        attacker: cyclops,
        blocker: other
    }));
}

#[test]
fn chandras_pyrohelix_never_reallocates_a_lost_targets_share() {
    let mut game = scenario(P);
    let victim = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    announce_card(&mut game, "Chandra's Pyrohelix");
    target(&mut game, victim);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    while game
        .legal_actions()
        .contains(&Action::AllocateTargetAmount { amount: 1 })
    {
        act(&mut game, Action::AllocateTargetAmount { amount: 1 });
    }
    pay_open(&mut game);
    game.move_object(victim, Zone::Exile);
    settle(&mut game);
    assert_eq!(game.state.players[1].life, 19);
}

#[test]
fn chandras_triumph_samples_its_controllers_chandra_only_when_resolving() {
    let mut game = scenario(P);
    let opposing = put(&mut game, Q, "Chandra, Awakened Inferno", Zone::Battlefield);
    game.add_counter(opposing, CounterKind::Loyalty, 10);
    cast_named(&mut game, "Chandra's Triumph", Some(Target::Card(opposing)));
    let mut strengthened = game.clone();
    let chandra = put(
        &mut strengthened,
        P,
        "Chandra, Novice Pyromancer",
        Zone::Battlefield,
    );
    strengthened.add_counter(chandra, CounterKind::Loyalty, 4);
    settle(&mut strengthened);
    assert_eq!(
        strengthened.counter_count(opposing, CounterKind::Loyalty),
        5
    );
    settle(&mut game);
    assert_eq!(game.counter_count(opposing, CounterKind::Loyalty), 7);
}

#[test]
fn cyclops_electromancer_counts_live_instant_and_sorcery_cards() {
    let mut game = scenario(P);
    let removal = put(&mut game, P, "Shock", Zone::Graveyard);
    put(&mut game, P, "Divination", Zone::Graveyard);
    put(&mut game, P, "Bear Cub", Zone::Graveyard);
    put(&mut game, Q, "Shock", Zone::Graveyard);
    let victim = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    cast_named(&mut game, "Cyclops Electromancer", None);
    pass_pair(&mut game);
    target(&mut game, victim);
    game.move_object(removal, Zone::Exile);
    settle(&mut game);
    assert_eq!(game.object_view(victim).damage, 1);
}

#[test]
fn demolish_destroys_an_artifact_or_land_but_not_an_ordinary_creature() {
    for name in ["Forest", "Short Bow"] {
        let mut game = scenario(P);
        let victim = put(&mut game, Q, name, Zone::Battlefield);
        let creature = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
        announce_card(&mut game, "Demolish");
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(creature),
            },
        );
        target(&mut game, victim);
        pay_open(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    }
}

#[test]
fn dreadhorde_twins_grant_trample_to_zombie_tokens_but_not_cards() {
    let mut game = scenario(P);
    let creature = put(&mut game, P, "Gravedigger", Zone::Battlefield);
    let token = spawn(
        &mut game,
        P,
        Card::from_catalogue_id(5258),
        Zone::Battlefield,
    );
    let twins = cast_named(&mut game, "Dreadhorde Twins", None);
    settle(&mut game);
    let army = game
        .controlled_token_ids(P)
        .find(|&id| game.has_subtype(id, "Army"))
        .unwrap();
    assert_eq!(stats(&game, army), (2, 2));
    for id in [token, army] {
        assert!(game.keywords(id).contains(Keywords::TRAMPLE));
    }
    assert!(!game.keywords(creature).contains(Keywords::TRAMPLE));
    game.move_object(twins, Zone::Graveyard);
    assert!(!game.keywords(army).contains(Keywords::TRAMPLE));
}

#[test]
fn heartfire_can_sacrifice_its_announced_creature_target_and_then_fizzles() {
    let mut game = scenario(P);
    let sacrifice = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let spell = announce_card(&mut game, "Heartfire");
    target(&mut game, sacrifice);
    let object = game.object_ref(enemy);
    reject(&mut game, Action::ChooseAdditionalCost { object });
    let object = game.object_ref(sacrifice);
    act(&mut game, Action::ChooseAdditionalCost { object });
    pay_open(&mut game);
    assert_eq!(game.object_view(sacrifice).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(game.object_view(enemy).damage, 0);
}

#[test]
fn honor_the_god_pharaoh_discards_before_drawing_and_amassing() {
    let mut game = scenario(P);
    let discard = put(&mut game, P, "Forest", Zone::Hand);
    announce_card(&mut game, "Honor the God-Pharaoh");
    let object = game.object_ref(discard);
    act(&mut game, Action::ChooseAdditionalCost { object });
    pay_open(&mut game);
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
    assert_eq!(game.state.players[0].cards_drawn_this_turn, 0);
    settle(&mut game);
    assert_eq!(game.state.players[0].cards_drawn_this_turn, 2);
    let army = game.controlled_token_ids(P).next().unwrap();
    assert!(game.has_subtype(army, "Zombie"));
    assert_eq!(stats(&game, army), (1, 1));
}

#[test]
fn jayas_greeting_scries_even_through_a_shield_counter() {
    let mut game = scenario(P);
    let victim = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    game.add_counter(victim, CounterKind::Shield, 1);
    cast_named(&mut game, "Jaya's Greeting", Some(Target::Card(victim)));
    pass_pair(&mut game);
    assert_eq!(game.object_view(victim).damage, 0);
    assert_eq!(game.counter_count(victim, CounterKind::Shield), 0);
    finish_scry(&mut game);
}

#[test]
fn nahiris_stoneblades_grows_only_the_surviving_chosen_creature() {
    let mut game = scenario(P);
    let first = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let last = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    announce_card(&mut game, "Nahiri's Stoneblades");
    target(&mut game, first);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(first),
        },
    );
    target(&mut game, last);
    pay_open(&mut game);
    game.move_object(last, Zone::Exile);
    settle(&mut game);
    assert_eq!(stats(&game, first), (4, 2));
    assert_eq!(game.object_view(last).zone, Zone::Exile);
}

#[test]
fn raging_kronch_needs_another_attacker_even_at_a_different_defender() {
    let mut game = scenario(P);
    let kronch = put(&mut game, P, "Raging Kronch", Zone::Battlefield);
    let ally = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let walker = put(&mut game, Q, "Vivien, Arkbow Ranger", Zone::Battlefield);
    game.add_counter(walker, CounterKind::Loyalty, 7);
    begin_attacks(&mut game);
    act(&mut game, Action::Attack { card: kronch });
    reject(&mut game, Action::FinishAttackers);
    let defender = game.object_ref(walker);
    act(
        &mut game,
        Action::AttackPlaneswalker {
            card: ally,
            defender,
        },
    );
    act(&mut game, Action::FinishAttackers);
    assert!(game.object_view(kronch).attacking && game.object_view(ally).attacking);
}

#[test]
fn samuts_sprint_grows_grants_haste_and_scries() {
    let mut game = scenario(P);
    let creature = put(&mut game, P, "Bear Cub", Zone::Hand);
    cast(&mut game, creature, None);
    settle(&mut game);
    cast_named(&mut game, "Samut's Sprint", Some(Target::Card(creature)));
    pass_pair(&mut game);
    finish_scry(&mut game);
    assert_eq!(stats(&game, creature), (4, 3));
    begin_attacks(&mut game);
    act(&mut game, Action::Attack { card: creature });
}

#[test]
fn sarkhans_catharsis_accepts_planeswalkers_but_not_creatures() {
    let mut game = scenario(P);
    let creature = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let walker = put(&mut game, Q, "Vivien, Arkbow Ranger", Zone::Battlefield);
    game.add_counter(walker, CounterKind::Loyalty, 6);
    announce_card(&mut game, "Sarkhan's Catharsis");
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(creature),
        },
    );
    target(&mut game, walker);
    pay_open(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 1);
}

#[test]
fn tibalts_rager_can_pump_then_deals_one_when_it_dies() {
    let mut game = scenario(P);
    let rager = put(&mut game, P, "Tibalt's Rager", Zone::Battlefield);
    activate(&mut game, rager);
    pay_open(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, rager), (3, 2));
    game.move_object(rager, Zone::Graveyard);
    game.prepare_triggers();
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    settle(&mut game);
    assert_eq!(game.state.players[1].life, 19);
}
