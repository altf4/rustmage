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
