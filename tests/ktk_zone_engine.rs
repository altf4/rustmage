//! Type-dependent graveyard replacements and competing extra-turn skips.
use crate::support::*;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules},
        *,
    },
    engine::{
        ability_world::CharacteristicWorld,
        funding::{FundingGoal, FundingState},
        *,
    },
};

const PROVIDER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    extras: &CardExtras {
        zone_replacement: Some(ZoneReplacementRule::ExileOpponentCreatureCards),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const EXTRA: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        zone_replacement: Some(ZoneReplacementRule::ExileSelfForExtraTurn),
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SkipExtraTurns],
    }],
    ..CardRules::EMPTY
};

const ARTIFACT: &str = "Swiftfoot Boots";
fn rules() -> fixture_rules::Guard {
    fixture_rules::activate(&[
        (Card::GrizzlyBears, &PROVIDER),
        (Card::from_name(ARTIFACT).unwrap(), &EXTRA),
    ])
}

fn advance(game: &mut Game) {
    game.state.step = Step::End;
    game.give_priority();
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn projected(game: &Game, player: Player, moves: &[(CardId, Zone)]) {
    let snapshot = game.snapshot();
    let goal = FundingGoal {
        actor: player,
        required: [0; 6],
        generic: 0,
        reserve: None,
        source: None,
    };
    let world = FundingState::from_game(game, &goal);
    let refs = moves
        .iter()
        .map(|&(id, _)| game.object_ref(id))
        .collect::<Vec<_>>();
    assert!(world.cost_departures(&refs, Zone::Graveyard, &mut |next| {
        for &(id, zone) in moves {
            assert_eq!(next.object(id).zone, zone, "object {id}");
        }
        true
    }));
    assert_eq!(snapshot, game.snapshot());
}

#[test]
fn creature_exile_uses_ownership_and_predeparture_characteristics() {
    let _rules = rules();
    for me in [Player::P0, Player::P1] {
        let them = me.other();
        let mut g = scenario(me);
        let source = put(&mut g, me, "Grizzly Bears", Zone::Battlefield);
        let borrowed = put(&mut g, them, "Hill Giant", Zone::Battlefield);
        let stolen = put(&mut g, me, "Bear Cub", Zone::Battlefield);
        g.change_controller(g.object_ref(borrowed), me);
        g.change_controller(g.object_ref(stolen), them);
        let token = g.state.objects.len() as CardId;
        g.create_tokens(them, Card::from_catalogue_id(5258), 1, false);
        let enchantment = put(&mut g, them, "Pacifism", Zone::Hand);
        let creature = put(&mut g, them, "Serra Angel", Zone::Hand);
        projected(
            &g,
            them,
            &[(creature, Zone::Exile), (enchantment, Zone::Graveyard)],
        );
        projected(
            &g,
            me,
            &[
                (source, Zone::Graveyard),
                (borrowed, Zone::Exile),
                (stolen, Zone::Graveyard),
                (token, Zone::Graveyard),
            ],
        );
        let wrath = put(&mut g, me, "Day of Judgment", Zone::Hand);
        cast(&mut g, wrath, None);
        settle(&mut g);
        assert_eq!(g.object_view(source).zone, Zone::Graveyard);
        assert_eq!(g.object_view(borrowed).zone, Zone::Exile);
        assert_eq!(g.object_view(stolen).zone, Zone::Graveyard);
        assert_eq!(g.object_view(token).zone, Zone::Outside);
    }
}

#[test]
fn only_opposing_creature_cards_are_replaced_in_other_zones() {
    const MILL: CardRules = CardRules {
        effect: Effect::Spell(TargetPlan::NONE, &[Instruction::mill(PlayerSet::Each, 2)]),
        ..CardRules::EMPTY
    };
    let _rules =
        fixture_rules::activate(&[(Card::GrizzlyBears, &PROVIDER), (Card::Divination, &MILL)]);
    for me in [Player::P0, Player::P1] {
        let them = me.other();
        let mut g = scenario(me);
        put(&mut g, me, "Grizzly Bears", Zone::Battlefield);
        let own = put(&mut g, me, "Hill Giant", Zone::Library);
        let opposing = put(&mut g, them, "Bear Cub", Zone::Library);
        let land = put(&mut g, them, "Plains", Zone::Library);
        let mill = put(&mut g, me, "Divination", Zone::Hand);
        cast(&mut g, mill, None);
        settle(&mut g);
        assert_eq!(g.object_view(own).zone, Zone::Graveyard);
        assert_eq!(g.object_view(opposing).zone, Zone::Exile);
        assert_eq!(g.object_view(land).zone, Zone::Graveyard);

        let spell = put(&mut g, them, "Serra Angel", Zone::Exile);
        g.grant_exile_play_permission_with_expiry(
            me,
            g.object_ref(spell),
            None,
            ExilePlayExpiry::WhileExiled,
        )
        .unwrap();
        let before = g.object_ref(spell);
        act(&mut g, Action::AnnounceExile { card: spell });
        pay(&mut g);
        let counter = put(&mut g, me, "Essence Scatter", Zone::Hand);
        if g.actor() != Some(me) {
            act(&mut g, Action::Pass);
        }
        cast(&mut g, counter, Some(Target::Spell(spell)));
        settle(&mut g);
        assert_eq!(g.object_view(spell).zone, Zone::Exile);
        assert_ne!(g.object_ref(spell), before);
        assert_eq!(g.object_view(counter).zone, Zone::Graveyard);
    }
}

#[test]
fn exile_replacement_grants_one_turn_to_the_last_controller() {
    let _rules = rules();
    for me in [Player::P0, Player::P1] {
        let mut g = scenario(me);
        let card = put(&mut g, me.other(), ARTIFACT, Zone::Battlefield);
        g.change_controller(g.object_ref(card), me);
        projected(&g, me, &[(card, Zone::Exile)]);
        assert!(g.state.turn_schedule.is_none());
        g.sacrifice_batch(&[(me, card)]);
        assert_eq!(g.object_view(card).zone, Zone::Exile);
        assert_eq!(g.state.turn_schedule.as_ref().unwrap().pending.len(), 1);
        advance(&mut g);
        assert_eq!(g.state.active, me);
        assert_eq!(g.state.turn, 4);
        advance(&mut g);
        assert_eq!(g.state.active, me.other());
        assert_eq!(g.state.turn, 5);
        assert!(g.state.turn_schedule.is_none());
    }
}

#[test]
fn skip_checks_the_provider_only_when_an_extra_turn_would_start() {
    let _rules = rules();
    let me = Player::P0;
    for removed in [false, true] {
        let mut g = scenario(me);
        let first = put(&mut g, me, ARTIFACT, Zone::Battlefield);
        let second = put(&mut g, me.other(), ARTIFACT, Zone::Battlefield);
        g.add_extra_turn(me.other(), false);
        g.sacrifice_batch(&[(me, first)]);
        assert_eq!(g.state.turn_schedule.as_ref().unwrap().pending.len(), 2);
        if removed {
            let bounce = put(&mut g, me, "Disperse", Zone::Hand);
            cast(&mut g, bounce, Some(Target::Card(second)));
            settle(&mut g);
            assert_eq!(g.object_view(second).zone, Zone::Hand);
        }
        advance(&mut g);
        assert_eq!(g.state.turn, 4);
        assert_eq!(g.state.active, if removed { me } else { me.other() });
        assert_eq!(g.state.turn_schedule.is_some(), removed);
    }
}

#[test]
fn each_affected_player_orders_their_own_competing_turn_skips() {
    let _rules = rules();
    let me = Player::P0;
    let mut g = scenario(me);
    put(&mut g, me, ARTIFACT, Zone::Battlefield);
    g.add_extra_turn(me, false);
    g.add_extra_turn(me.other(), false);
    g.state.turn_skips = Some(Box::new([1, 1]));
    advance(&mut g);
    assert_eq!(
        g.state.pending,
        Pending::SpendTurnSkip { player: me.other() }
    );
    reject(&mut g, Action::Pass);
    act(&mut g, Action::ChooseOptional { accept: false });
    assert_eq!(g.state.pending, Pending::SpendTurnSkip { player: me });
    act(&mut g, Action::ChooseOptional { accept: true });
    // P1 kept a skip for the ordinary turn. P0 spent theirs on the extra turn.
    assert_eq!(g.state.active, me);
    assert_eq!(g.state.turn, 4);
    assert!(g.state.turn_schedule.is_none());
    assert!(g.state.turn_skips.is_none());
}

#[test]
fn a_face_down_land_is_a_creature_at_death_but_not_in_the_library() {
    let _rules = rules();
    let me = Player::P0;
    let mut g = scenario(me);
    put(&mut g, me.other(), "Grizzly Bears", Zone::Battlefield);
    let land = put(&mut g, me, "Plains", Zone::Library);
    let manifest = put(&mut g, me, "Soul Summons", Zone::Hand);
    cast(&mut g, manifest, None);
    settle(&mut g);
    assert!(g.is_face_down(g.object_ref(land)));
    projected(&g, me, &[(land, Zone::Exile)]);
    g.sacrifice_batch(&[(me, land)]);
    assert_eq!(g.object_view(land).zone, Zone::Exile);
    assert_eq!(g.object_view(land).card, Card::Plains);
    assert!(!g.object_view(land).is_creature());
}
