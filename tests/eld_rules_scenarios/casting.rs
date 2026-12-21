//! Spell restrictions, alternate costs and the point at which a cast counts.
use crate::{eld::branch, support::*};
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const P: Player = Player::P0;
const FIRST: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GainLife(PlayerSet::Controller, 1)],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SelfFreeFirstSpellThisGame],
    }],
    ..CardRules::EMPTY
};
const LIMITED: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::NoncreatureSpellCastLimit(
            std::num::NonZeroU64::new(1).unwrap(),
        )],
    }],
    ..CardRules::EMPTY
};
const FIRES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::ControllerOwnTurnSpellCastLimit(2)],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::FreeSpellCastAtMostControlledLands],
        },
    ],
    ..CardRules::EMPTY
};
const FURTHER: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::LimitFurtherControllerSpellsThisTurn(1)],
    ),
    ..CardRules::EMPTY
};
fn provider() -> Card {
    Card::from_name("Phyrexian Arena").unwrap()
}
fn free(card: CardId, face: CastFace) -> Action {
    Action::AnnounceFree {
        card,
        face,
        flash_surcharge: false,
    }
}
#[test]
fn first_spell_is_personal_ignores_failed_announcements_and_survives_the_turn_boundary() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &FIRST)]);
    let mut game = scenario(P.other());
    let bear = put(&mut game, P.other(), "Grizzly Bears", Zone::Hand);
    reject(&mut game, free(bear, CastFace::Normal));
    cast(&mut game, bear, None);
    let first = spawn(&mut game, P, Card::Shock, Zone::Hand);
    let second = spawn(&mut game, P, Card::Shock, Zone::Hand);
    let unavailable = spawn(&mut game, P, Card::Shock, Zone::Graveyard);
    act(&mut game, Action::Pass);
    game.state.players[0].mana = [0; 6];
    reject(&mut game, free(unavailable, CastFace::Normal));
    reject(&mut game, Action::AnnounceCast { card: first });
    branch(&mut game, free(first, CastFace::Normal));
    assert!(!game.state.players[0].has_cast_spell_this_game);
    pay(&mut game);
    assert!(game.state.players[0].has_cast_spell_this_game);
    settle(&mut game);
    assert_eq!(game.state.players[0].life, 21);
    game.finish_cleanup();
    assert_eq!(game.state.players[0].spells_cast_this_turn, 0);
    assert_eq!(game.actor(), Some(P));
    reject(&mut game, free(second, CastFace::Normal));
}
#[test]
fn noncreature_limit_uses_the_chosen_face_and_captures_both_players_prior_casts() {
    let _rules = fixture_rules::activate(&[(provider(), &LIMITED)]);
    let mut game = scenario(P);
    let shock = spawn(&mut game, P, Card::Shock, Zone::Hand);
    let negate = put(&mut game, P.other(), "Negate", Zone::Hand);
    cast(&mut game, shock, Some(Target::Player(P.other())));
    act(&mut game, Action::Pass);
    cast(&mut game, negate, Some(Target::Spell(shock)));
    settle(&mut game);
    let rule = spawn(&mut game, P, provider(), Zone::Battlefield);
    let familiar = put(&mut game, P, "Frolicking Familiar", Zone::Hand);
    let enemy = spawn(&mut game, P.other(), Card::Shock, Zone::Hand);
    for player in [P, P.other()] {
        assert!(game.observe(player).noncreature_casting_prohibited);
    }
    reject(&mut game, Action::AnnounceAdventure { card: familiar });
    let mut removed = game.clone();
    removed.move_object(rule, Zone::Graveyard);
    branch(&mut removed, Action::AnnounceAdventure { card: familiar });
    cast(&mut game, familiar, None);
    act(&mut game, Action::Pass);
    reject(&mut game, Action::AnnounceCast { card: enemy });
    settle(&mut game);
    assert!(game.on_battlefield(familiar));
    assert_eq!(game.state.players[0].creature_spells_cast_this_turn, 1);
}
#[test]
fn free_faces_require_their_own_timing_origin_and_land_threshold() {
    let _rules = fixture_rules::activate(&[(provider(), &FIRES)]);
    let mut game = scenario(P);
    let source = spawn(&mut game, P, provider(), Zone::Battlefield);
    let land = spawn(&mut game, P, Card::Forest, Zone::Battlefield);
    spawn(&mut game, P.other(), Card::Forest, Zone::Battlefield);
    let familiar = put(&mut game, P, "Frolicking Familiar", Zone::Hand);
    let enemy = spawn(&mut game, P.other(), Card::Shock, Zone::Hand);
    let bear = spawn(&mut game, P, Card::GrizzlyBears, Zone::Hand);
    reject(&mut game, free(bear, CastFace::Normal));
    reject(&mut game, free(familiar, CastFace::Normal));
    branch(&mut game, free(familiar, CastFace::Adventure));
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(P.other()),
        },
    );
    pay(&mut game);
    assert!(!game.object_view(land).tapped);
    act(&mut game, Action::Pass);
    reject(&mut game, free(enemy, CastFace::Normal));
    assert!(
        game.legal_actions()
            .contains(&Action::AnnounceCast { card: enemy })
    );
    settle(&mut game);
    assert_eq!(game.object_view(familiar).zone, Zone::Exile);
    for _ in 0..2 {
        spawn(&mut game, P, Card::Forest, Zone::Battlefield);
    }
    reject(&mut game, free(familiar, CastFace::Adventure));
    assert!(
        game.legal_actions()
            .contains(&Action::AnnounceExile { card: familiar })
    );
    branch(&mut game, free(familiar, CastFace::Normal));
    pay(&mut game);
    settle(&mut game);
    assert!(game.on_battlefield(familiar));
    assert!(game.observe(P).casting_prohibited);
    reject(&mut game, free(bear, CastFace::Normal));
    reject(&mut game, Action::AnnounceCast { card: bear });
    game.move_object(source, Zone::Exile);
    assert!(!game.observe(P).casting_prohibited);
    cast(&mut game, bear, None);
}

#[test]
fn the_own_turn_limit_rechecks_control_and_includes_already_cast_spells() {
    let _rules = fixture_rules::activate(&[(provider(), &FIRES)]);
    let mut game = scenario(P);
    let instant = spawn(&mut game, P, Card::Shock, Zone::Hand);
    for _ in 0..2 {
        let bear = spawn(&mut game, P, Card::GrizzlyBears, Zone::Hand);
        cast(&mut game, bear, None);
        settle(&mut game);
    }
    let source = spawn(&mut game, P, provider(), Zone::Battlefield);
    reject(&mut game, Action::AnnounceCast { card: instant });
    game.state.objects[source as usize].controller = P.other();
    assert!(game.observe(P.other()).casting_prohibited);
    cast(&mut game, instant, Some(Target::Player(P.other())));
    let reply = spawn(&mut game, P.other(), Card::Shock, Zone::Hand);
    act(&mut game, Action::Pass);
    reject(&mut game, Action::AnnounceCast { card: reply });
    game.move_object(source, Zone::Graveyard);
    cast(&mut game, reply, Some(Target::Player(P)));
    settle(&mut game);
    assert_eq!(game.state.players[0].life, 18);
}

#[test]
fn resolving_a_later_allowance_cannot_relax_an_earlier_one() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &FURTHER)]);
    let mut game = scenario(P);
    let bear = spawn(&mut game, P, Card::GrizzlyBears, Zone::Hand);
    cast(&mut game, bear, None);
    settle(&mut game);
    for remaining in [1, 0] {
        let instant = spawn(&mut game, P, Card::Shock, Zone::Hand);
        cast(&mut game, instant, None);
        act(&mut game, Action::Pass);
        branch(&mut game, Action::Pass);
        for player in [P, P.other()] {
            assert_eq!(
                game.observe(player).players[0].spell_allowance_until_cleanup,
                Some(remaining)
            );
        }
        assert!(!game.observe(P.other()).casting_prohibited);
    }
    let final_spell = spawn(&mut game, P, Card::Shock, Zone::Hand);
    reject(&mut game, Action::AnnounceCast { card: final_spell });
    let land = spawn(&mut game, P, Card::Island, Zone::Hand);
    branch(&mut game, Action::PlayLand { card: land });
    game.finish_cleanup();
    assert_eq!(
        game.observe(P).players[0].spell_allowance_until_cleanup,
        None
    );
    assert!(!game.observe(P).casting_prohibited);
}

#[test]
fn overlapping_free_choices_do_not_duplicate_the_same_zero_x_announcement() {
    let _rules = fixture_rules::activate(&[(provider(), &FIRES)]);
    let mut game = scenario(P);
    spawn(&mut game, P, provider(), Zone::Battlefield);
    spawn(&mut game, P, Card::Forest, Zone::Battlefield);
    let body = put(&mut game, P, "Shivan Devastator", Zone::Hand);
    let action = free(body, CastFace::Normal);
    let count = |g: &Game| g.legal_actions().iter().filter(|a| **a == action).count();
    assert_eq!(count(&game), 1);
    put(&mut game, P, "Omnipresence", Zone::Battlefield);
    spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield);
    assert_eq!(count(&game), 1);
    assert!(
        game.legal_actions()
            .contains(&Action::AnnounceCast { card: body })
    );
    branch(&mut game, action);
    reject(&mut game, Action::ChooseX { value: 1 });
    pay(&mut game);
    let spell = game.state.stack.last().unwrap();
    assert_eq!(spell.x, Some(0));
    assert_eq!(spell.cast.unwrap().payment, [0; 6]);
    settle(&mut game);
    assert_eq!(game.object_view(body).zone, Zone::Graveyard);
}

fn empty_with_fires(lands: usize) -> Game {
    let mut g = scenario(P);
    put(&mut g, P, "Fires of Invention", Zone::Battlefield);
    for _ in 0..lands {
        let land = put(&mut g, P, "Mountain", Zone::Battlefield);
        g.state.objects[land as usize].tapped = true;
    }
    g.state.players[0].mana = [0; 6];
    g
}

fn witness_pair(g: &mut Game, spell: &str) -> (CardId, CardId) {
    let witness = put(g, P, "Unlucky Witness", Zone::Battlefield);
    let land = put(g, P, "Forest", Zone::Library);
    let card = put(g, P, spell, Zone::Library);
    let removal = put(g, P.other(), "Murder", Zone::Hand);
    act(g, Action::Pass);
    cast(g, removal, Some(Target::Card(witness)));
    settle(g);
    assert_eq!(g.object_view(land).zone, Zone::Exile);
    assert_eq!(g.object_view(card).zone, Zone::Exile);
    assert_eq!(g.observe(P).paid_exile_allowances.len(), 1);
    assert_eq!(g.state.players[0].spells_cast_this_turn, 0);
    (card, land)
}

fn offered_free_cast(g: &Game, card: CardId) -> Action {
    let legal = g.legal_actions();
    let mut choices = legal.iter().filter(|a| {
        matches!(a,
            Action::AnnounceFreeWithOrigin { object, .. }
            | Action::AnnounceGraveyardPaid { object, method:CastMethod::Free,.. }
            if *object == g.object_ref(card)
        )
    });
    let action = choices
        .next()
        .unwrap_or_else(|| panic!("missing free cast of {card} among {legal:?}"));
    assert!(
        choices.next().is_none(),
        "unexpected second free route for {card}"
    );
    action.clone()
}

#[test]
fn fires_can_pay_zero_for_a_witness_spell_but_still_spends_the_single_play() {
    let mut g = empty_with_fires(2);
    let (card, land) = witness_pair(&mut g, "Bear Cub");
    let allowance = g.observe(P).paid_exile_allowances[0].id;
    let play = Action::PlayExileAllowanceLand {
        object: g.object_ref(land),
        allowance,
    };
    assert!(g.legal_actions().contains(&play));
    let free = offered_free_cast(&g, card);
    let object = g.object_ref(card);
    let from_allowance = |allowance| Action::AnnounceFreeWithOrigin {
        object,
        face: CastFace::Normal,
        flash_surcharge: false,
        origin: PaidCastOrigin::ExileAllowance { object, allowance },
    };
    assert_eq!(free, from_allowance(allowance));
    assert_eq!(
        serde_json::from_value::<Action>(serde_json::to_value(&free).unwrap()).unwrap(),
        free
    );
    reject(&mut g, from_allowance(allowance + 1));
    reject(
        &mut g,
        Action::AnnounceFree {
            card,
            face: CastFace::Normal,
            flash_surcharge: false,
        },
    );
    let mut land_only = g.clone();
    branch(&mut land_only, play.clone());
    reject(&mut land_only, free.clone());
    branch(&mut g, free);
    branch(&mut g, Action::PayCosts { payment: [0; 6] });
    assert!(g.observe(P).paid_exile_allowances.is_empty());
    settle(&mut g);
    assert!(g.on_battlefield(card));
    reject(&mut g, play);
}

#[test]
fn fires_can_cast_a_small_creature_under_lurrus_once_without_paying_its_mana_cost() {
    let mut g = empty_with_fires(2);
    put(&mut g, P, "Lurrus of the Dream-Den", Zone::Battlefield);
    let first = put(&mut g, P, "Bear Cub", Zone::Graveyard);
    let second = put(&mut g, P, "Aegis Turtle", Zone::Graveyard);
    let a = offered_free_cast(&g, first);
    let b = offered_free_cast(&g, second);
    branch(&mut g, a);
    branch(&mut g, Action::PayCosts { payment: [0; 6] });
    settle(&mut g);
    assert!(g.on_battlefield(first));
    reject(&mut g, b);
}

fn activate_at(g: &mut Game, name: &str, ability: u16, target: CardId) -> CardId {
    let card = put(g, P, name, Zone::Battlefield);
    act(
        g,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
    crate::eld::aim(g, Target::Card(target));
    card
}

#[test]
fn fires_can_cast_for_zero_and_still_pay_mavindas_target_surcharge() {
    let mut g = empty_with_fires(1);
    let shock = put(&mut g, P, "Shock", Zone::Graveyard);
    let mavinda = activate_at(&mut g, "Mavinda, Students' Advocate", 0, shock);
    if g.state.announcing.is_some() {
        pay(&mut g);
    }
    settle(&mut g);
    let permission = g.observe(P).paid_graveyard_cast_permissions[0].id;
    let action = Action::AnnounceGraveyardPaid {
        object: g.object_ref(shock),
        permission,
        face: CastFace::Normal,
        method: CastMethod::Free,
        flash_surcharge: false,
    };
    let mut taxed = g.clone();
    taxed.state.players[0].mana[5] = 8;
    branch(&mut taxed, action.clone());
    crate::eld::aim(&mut taxed, Target::Player(P.other()));
    reject(&mut taxed, Action::PayCosts { payment: [0; 6] });
    branch(
        &mut taxed,
        Action::PayCosts {
            payment: [0, 0, 0, 0, 0, 8],
        },
    );
    settle(&mut taxed);
    assert_eq!(taxed.state.players[1].life, 18);
    assert_eq!(taxed.object_view(shock).zone, Zone::Exile);
    branch(&mut g, action);
    crate::eld::aim(&mut g, Target::Card(mavinda));
    branch(&mut g, Action::PayCosts { payment: [0; 6] });
    settle(&mut g);
    assert_eq!(g.object_view(mavinda).damage, 2);
    assert_eq!(g.object_view(shock).zone, Zone::Exile);
}

#[test]
fn fires_can_cast_a_linked_dinosaur_or_a_small_graveyard_creature_with_finality() {
    for (provider, spell, linked) in [
        ("Intrepid Paleontologist", "Belligerent Yearling", true),
        ("Leonardo, Sewer Samurai", "Cauldron Familiar", false),
    ] {
        let mut g = empty_with_fires(2);
        let card = put(&mut g, P, spell, Zone::Graveyard);
        if linked {
            g.state.players[0].mana[5] = 2;
            activate_at(&mut g, provider, 1, card);
            pay(&mut g);
            settle(&mut g);
            assert_eq!(g.object_view(card).zone, Zone::Exile);
        } else {
            put(&mut g, P, provider, Zone::Battlefield);
        }
        let cast = offered_free_cast(&g, card);
        branch(&mut g, cast);
        branch(&mut g, Action::PayCosts { payment: [0; 6] });
        settle(&mut g);
        assert_eq!(g.counter_count(card, CounterKind::Finality), 1);
    }
}

fn clause(g: &mut Game, matches: impl Fn(CastCostClause) -> bool) {
    if g.legal_actions().contains(&Action::BeginOrderedCosts) {
        act(g, Action::BeginOrderedCosts);
    }
    let clause = g
        .observe(P)
        .cast_costs
        .unwrap()
        .clauses
        .iter()
        .position(|row| !row.paid && matches(row.clause))
        .unwrap() as u16;
    act(g, Action::ChooseCastCost { clause });
}

#[test]
fn fires_can_waive_dawnhand_mana_only_after_three_counters_are_available() {
    let mut g = empty_with_fires(2);
    let card = put(&mut g, P, "Bear Cub", Zone::Graveyard);
    let donor = put(&mut g, P, "Gigantosaurus", Zone::Battlefield);
    let object = g.object_ref(donor);
    activate_at(&mut g, "Dawnhand Dissident", 1, card);
    if !matches!(g.state.pending, Pending::AdditionalCost { .. }) {
        clause(&mut g, |c| c == CastCostClause::Additional);
    }
    act(&mut g, Action::ChooseAdditionalCost { object });
    if matches!(g.state.pending, Pending::CastCosts { .. }) {
        clause(&mut g, |c| c == CastCostClause::Mana);
    }
    if g.state.announcing.is_some() {
        pay(&mut g);
    }
    settle(&mut g);
    assert_eq!(g.object_view(card).zone, Zone::Exile);
    assert_eq!(g.counter_count(donor, CounterKind::MinusOne), 2);
    let mut short = g.clone();
    g.add_counter(donor, CounterKind::MinusOne, 1);
    let cast = offered_free_cast(&g, card);
    reject(&mut short, cast.clone());
    branch(&mut g, cast);
    clause(&mut g, |c| matches!(c, CastCostClause::OriginCounters(_)));
    for _ in 0..3 {
        act(
            &mut g,
            Action::ChooseCreatureCounterCost {
                object,
                counter: CounterKind::MinusOne,
            },
        );
    }
    if matches!(g.state.pending, Pending::CastCosts { .. }) {
        clause(&mut g, |c| c == CastCostClause::Mana);
    }
    if g.state.announcing.is_some() {
        pay(&mut g);
    }
    settle(&mut g);
    assert!(g.on_battlefield(card));
    assert_eq!(g.counter_count(donor, CounterKind::MinusOne), 0);
}

#[test]
fn fires_can_pay_for_the_prototype_selected_from_a_private_wish_or_holodeck_offer() {
    let card = Card::from_name("Rootwire Amalgam").unwrap();
    let config = Game::new_with_outside(
        Config {
            decks: [vec![Card::Forest; 7], vec![Card::Forest; 7]],
            seed: 12,
            starting_player: P,
            deck_rules: DeckRules::Freeform,
        },
        OutsideGameConfig {
            mode: OutsideGameMode::CasualCollection,
            pools: [vec![card], vec![]],
        },
    )
    .unwrap();
    for wish in [true, false] {
        let mut g = empty_with_fires(3);
        g.state.outside_game = config.state.outside_game.clone();
        let selection = outside_choices::Selection::Pool(0);
        let select = if wish {
            let id = put(&mut g, P, "Wish", Zone::Hand);
            act(&mut g, free(id, CastFace::Normal));
            pay(&mut g);
            settle(&mut g);
            Action::SelectGrantedOutsidePlay { selection }
        } else {
            let source = put(&mut g, P, "The Holodeck", Zone::Battlefield);
            Action::SelectOutsideSourcePlay {
                source: g.object_ref(source),
                selection,
            }
        };
        let before = g.snapshot();
        branch(&mut g, select.clone());
        assert!(g.observe(P.other()).actions.is_empty());
        let id = g.state.outside_play.as_ref().unwrap().object.card;
        assert!(
            g.observe(P.other())
                .objects
                .iter()
                .all(|o| o.reference.card != id)
        );
        let mut cancel = g.clone();
        act(&mut cancel, Action::CancelOutsideSourcePlay);
        assert_eq!(cancel.snapshot(), before);
        let cast = offered_free_cast(&g, id);
        assert!(matches!(
            cast,
            Action::AnnounceFreeWithOrigin {
                face: CastFace::Prototype,
                ..
            }
        ));
        branch(&mut g, cast);
        branch(&mut g, Action::PayCosts { payment: [0; 6] });
        settle(&mut g);
        assert_eq!(stats(&g, id), (2, 3));
        let public = g.observe(P.other());
        let visible = public
            .objects
            .iter()
            .find(|o| o.reference == g.object_ref(id))
            .unwrap();
        assert_eq!(visible.zone, Zone::Battlefield);
        assert_eq!(Some(visible.card), card.prototype());
        reject(&mut g, select);
    }
}

#[test]
fn first_spell_can_come_from_an_exact_grant_and_still_requires_maestros_sacrifice() {
    for provider in [
        "Vohar, Vodalian Desecrator",
        "Maestros Ascendancy",
        "Unlucky Witness",
    ] {
        let mut g = scenario(P);
        let name = "Once Upon a Time";
        let card = if provider == "Unlucky Witness" {
            witness_pair(&mut g, name).0
        } else {
            let card = put(&mut g, P, name, Zone::Graveyard);
            if provider == "Maestros Ascendancy" {
                put(&mut g, P, provider, Zone::Battlefield);
            } else {
                activate_at(&mut g, provider, 1, card);
                pay(&mut g);
                settle(&mut g);
            }
            card
        };
        g.state.players[0].mana = [0; 6];
        let later = put(&mut g, P, name, Zone::Hand);
        let mut empty = g.clone();
        let body = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let action = offered_free_cast(&g, card);
        branch(&mut g, action.clone());
        if provider == "Maestros Ascendancy" {
            reject(&mut empty, action);
            clause(&mut g, |c| {
                matches!(c, CastCostClause::OriginSacrificeCreature(_))
            });
            let object = g.object_ref(body);
            branch(&mut g, Action::ChooseAdditionalCost { object });
            clause(&mut g, |c| c == CastCostClause::Mana);
        }
        branch(&mut g, Action::PayCosts { payment: [0; 6] });
        assert!(g.state.players[0].has_cast_spell_this_game);
        assert!(g.observe(P).paid_exile_allowances.is_empty());
        assert!(g.observe(P).paid_graveyard_cast_permissions.is_empty());
        assert_eq!(g.on_battlefield(body), provider != "Maestros Ascendancy");
        reject(&mut g, free(later, CastFace::Normal));
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        act(&mut g, Action::FinishLibrarySelection);
        settle(&mut g);
        assert_eq!(
            g.object_view(card).zone,
            if provider == "Unlucky Witness" {
                Zone::Graveyard
            } else {
                Zone::Exile
            }
        );
    }
}

#[test]
fn fires_can_cast_the_eligible_adventure_and_leave_the_creatures_exile_permission_intact() {
    let mut g = empty_with_fires(2);
    let target = put(&mut g, P.other(), "Hill Giant", Zone::Battlefield);
    let (card, _) = witness_pair(&mut g, "Brazen Borrower");
    let a = offered_free_cast(&g, card);
    assert!(matches!(
        a,
        Action::AnnounceFreeWithOrigin {
            face: CastFace::Adventure,
            ..
        }
    ));
    branch(&mut g, a);
    crate::eld::aim(&mut g, Target::Card(target));
    pay(&mut g);
    settle(&mut g);
    assert!(g.observe(P).paid_exile_allowances.is_empty());
    assert_eq!(g.object_view(target).zone, Zone::Hand);
    assert!(g.can_play_adventure(P, card));
    reject(&mut g, free(card, CastFace::Normal));
    let third = put(&mut g, P, "Mountain", Zone::Battlefield);
    g.state.objects[third as usize].tapped = true;
    branch(&mut g, free(card, CastFace::Normal));
    pay(&mut g);
    settle(&mut g);
    assert!(g.on_battlefield(card));
}
