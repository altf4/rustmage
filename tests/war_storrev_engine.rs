//! Combat-local graveyard legality uses each card’s exact arrival.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::authored::{CardRules, one},
    cards::*,
    engine::*,
};

const OLD_GRAVEYARD_CARD: TargetRule = TargetRule::Filtered {
    base: &TargetRule::Object {
        zone: TargetZone::Graveyard,
        kinds: 1 | PLANESWALKER_KIND as u8,
        relation: 0,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    },
    predicate: &TargetPredicate::NotPutInGraveyardThisCombat,
};
const RETURN_ON_DAMAGE: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SourceCombatDamagePlayerOrPlaneswalker,
        targets: one(OLD_GRAVEYARD_CARD),
        program: &[Instruction::ReturnToHand],
    }],
    ..CardRules::EMPTY
};

fn begin_combat(game: &mut Game) {
    game.begin_step(Step::BeginCombat);
    game.give_priority();
}

fn reach(game: &mut Game, ready: impl Fn(&Game) -> bool) {
    for _ in 0..36 {
        if ready(game) {
            return;
        }
        if let Some(range) = game.damage_assignment_range() {
            act(
                game,
                Action::AssignDamage {
                    target: range.target,
                    amount: range.minimum,
                },
            );
        } else {
            choose(game, |action| {
                matches!(
                    action,
                    Action::Pass | Action::FinishAttackers | Action::FinishBlockers
                )
            });
        }
    }
    panic!("combat decision did not arrive");
}

fn attack(game: &mut Game, id: CardId) {
    reach(game, |game| game.state.pending == Pending::Attackers);
    act(game, Action::Attack { card: id });
    act(game, Action::FinishAttackers);
}

fn choose_card(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

#[test]
fn graveyard_arrivals_from_any_zone_are_excluded_only_in_the_current_combat() {
    let source = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(source, &RETURN_ON_DAMAGE)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let donor = spawn(&mut game, opponent, source, Zone::Battlefield);
        let donor_object = game.object_ref(donor);
        game.record_control(donor_object, player, None);
        game.grant_keyword_effects(&[donor], donor_object, Keywords::HASTE);
        let prior = put(&mut game, player, "Vivien, Arkbow Ranger", Zone::Graveyard);
        let enemy = put(&mut game, opponent, "Bear Cub", Zone::Graveyard);
        let milled = put(&mut game, player, "Bear Cub", Zone::Library);
        let discarded = put(&mut game, player, "Grizzly Bears", Zone::Graveyard);
        let old = game.object_ref(discarded);
        begin_combat(&mut game);
        game.move_object(milled, Zone::Graveyard);
        game.move_object(discarded, Zone::Hand);
        game.move_object(discarded, Zone::Graveyard);
        assert_ne!(game.object_ref(discarded), old);
        attack(&mut game, donor);
        reach(&mut game, |game| {
            matches!(game.state.pending, Pending::Targets { .. })
        });
        assert_eq!(game.semantic_actor(), Some(player));
        for card in [milled, discarded, enemy] {
            reject(&mut game, choose_card(card));
        }
        let checkpoint = game.snapshot();
        let keep = choose_card(prior);
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == keep)
            .unwrap();
        act(&mut game, keep);
        let raw = game.snapshot();
        game.restore(&checkpoint).unwrap();
        game.apply_index(player, game.revision(), index).unwrap();
        assert!(game.snapshot() == raw);
        settle(&mut game);
        assert_eq!(game.object_view(prior).zone, Zone::Hand);
        reach(&mut game, |game| {
            game.state.step == Step::Main2 && game.state.pending == Pending::Priority
        });

        let second = spawn(&mut game, player, source, Zone::Battlefield);
        begin_combat(&mut game);
        attack(&mut game, second);
        reach(&mut game, |game| {
            matches!(game.state.pending, Pending::Targets { .. })
        });
        assert!(game.legal_actions().contains(&choose_card(discarded)));
        act(&mut game, choose_card(milled));
        settle(&mut game);
        assert_eq!(game.object_view(milled).zone, Zone::Hand);
    }
}

#[test]
fn the_dead_damage_source_cannot_be_its_own_return_target() {
    let source = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(source, &RETURN_ON_DAMAGE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let attacker = spawn(&mut game, player, source, Zone::Battlefield);
    let blocker = put(
        &mut game,
        player.other(),
        "Leafkin Avenger",
        Zone::Battlefield,
    );
    let previous = put(&mut game, player, "Bear Cub", Zone::Graveyard);
    begin_combat(&mut game);
    attack(&mut game, attacker);
    reach(&mut game, |game| game.state.pending == Pending::Blockers);
    act(&mut game, Action::Block { blocker, attacker });
    act(&mut game, Action::FinishBlockers);
    reach(&mut game, |game| {
        matches!(game.state.pending, Pending::Targets { .. })
    });
    assert_eq!(game.object_view(attacker).zone, Zone::Graveyard);
    assert_eq!(game.object_view(blocker).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.other().index()].life, 18);
    reject(&mut game, choose_card(attacker));
    act(&mut game, choose_card(previous));
    settle(&mut game);
    assert_eq!(game.object_view(previous).zone, Zone::Hand);
}
