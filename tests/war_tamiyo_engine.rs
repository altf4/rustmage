//! Tamiyo’s restriction precedes choices and zone replacement, using the effect controller.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const PROTECTION: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentCausedDiscardAndSacrificeProhibited],
    }],
    ..CardRules::EMPTY
};

const SIMULTANEOUS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Discard(PlayerSet::Each, 1),
            Instruction::EachPlayerSacrificesCreatures(1),
        ],
    ),
    ..CardRules::EMPTY
};

const ALTERNATIVES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::MayDiscardOrLoseLife {
                players: PlayerSet::Opponent,
                amount: 2,
            },
            Instruction::MaySacrificeOrLoseLife {
                players: PlayerSet::Opponent,
                filter: SacrificeFilter {
                    kinds: 1,
                    keywords: Keywords::NONE,
                    source_only: false,
                    nonland: false,
                    other: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
                life: 3,
            },
        ],
    ),
    ..CardRules::EMPTY
};

const RANDOM: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DiscardRandom(PlayerSet::Opponent, 1)],
    ),
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn opponent_discard_and_sacrifice_skip_only_the_protected_seat_in_simultaneous_choices() {
    let provider = named("Hill Giant");
    let spell = named("Opt");
    let _rules = fixture_rules::activate(&[(provider, &PROTECTION), (spell, &SIMULTANEOUS)]);
    for caster in [Player::P0, Player::P1] {
        let protected = caster.other();
        let mut game = scenario(caster);
        spawn(&mut game, protected, provider, Zone::Battlefield);
        let hand = put(&mut game, caster, "Forest", Zone::Hand);
        let baloth = put(&mut game, protected, "Obstinate Baloth", Zone::Hand);
        let sacrifice = put(&mut game, caster, "Bear Cub", Zone::Battlefield);
        let protected_creature = put(&mut game, protected, "Grizzly Bears", Zone::Battlefield);
        let spell = spawn(&mut game, caster, spell, Zone::Hand);
        cast(&mut game, spell, None);
        pass_pair(&mut game);
        assert_eq!(game.semantic_actor(), Some(caster));
        reject(&mut game, Action::Discard { card: baloth });
        act(&mut game, Action::Discard { card: hand });
        assert_eq!(game.semantic_actor(), Some(caster));
        assert_eq!(game.object_view(hand).zone, Zone::Graveyard);
        let object = game.object_ref(sacrifice);
        let other = game.object_ref(protected_creature);
        reject(&mut game, Action::Sacrifice { object: other });
        let root = game.snapshot();
        let action = Action::Sacrifice { object };
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == action)
            .unwrap();
        act(&mut game, action);
        let raw = game.snapshot();
        game.restore(&root).unwrap();
        game.apply_index(caster, game.revision(), index).unwrap();
        assert!(game.snapshot() == raw);
        assert_eq!(game.state.pending, Pending::Priority);
        assert_eq!(game.object_view(sacrifice).zone, Zone::Graveyard);
        assert_eq!(game.object_view(protected_creature).zone, Zone::Battlefield);
        assert_eq!(game.object_view(baloth).zone, Zone::Hand);
        assert!(game.state.stack.is_empty());
    }
}

#[test]
fn blocked_optional_payments_take_the_unpaid_branch_without_a_decision() {
    let provider = named("Hill Giant");
    let spell = named("Opt");
    let _rules = fixture_rules::activate(&[(provider, &PROTECTION), (spell, &ALTERNATIVES)]);
    let caster = Player::P0;
    let protected = caster.other();
    let mut game = scenario(caster);
    let defender = spawn(&mut game, protected, provider, Zone::Battlefield);
    let hand = put(&mut game, protected, "Forest", Zone::Hand);
    let spell = spawn(&mut game, caster, spell, Zone::Hand);
    cast(&mut game, spell, None);
    pass_pair(&mut game);
    assert_eq!(game.state.pending, Pending::Priority);
    assert_eq!(game.state.players[protected.index()].life, 15);
    assert_eq!(game.object_view(hand).zone, Zone::Hand);
    assert_eq!(game.object_view(defender).zone, Zone::Battlefield);
}

#[test]
fn forced_random_discard_stops_before_rng_and_the_opponent_discard_entry_replacement() {
    let provider = named("Hill Giant");
    let spell = named("Opt");
    let _rules = fixture_rules::activate(&[(provider, &PROTECTION), (spell, &RANDOM)]);
    let caster = Player::P1;
    let protected = caster.other();
    let mut allowed = scenario(caster);
    let baloth = put(&mut allowed, protected, "Obstinate Baloth", Zone::Hand);
    let spell = spawn(&mut allowed, caster, spell, Zone::Hand);
    let mut blocked = allowed.clone();
    spawn(&mut blocked, protected, provider, Zone::Battlefield);
    put(&mut blocked, protected, "Forest", Zone::Hand);
    let rng = blocked.state.rng.0;
    for (game, zone) in [
        (&mut blocked, Zone::Hand),
        (&mut allowed, Zone::Battlefield),
    ] {
        cast(game, spell, None);
        settle(game);
        assert_eq!(game.object_view(baloth).zone, zone);
    }
    assert_eq!(blocked.state.rng.0, rng);
    assert_eq!(blocked.state.players[protected.index()].life, 20);
    assert_eq!(allowed.state.players[protected.index()].life, 24);
}

#[test]
fn own_discard_and_sacrifice_payments_and_lethal_damage_remain_legal() {
    let provider = named("Hill Giant");
    let _rules = fixture_rules::activate(&[(provider, &PROTECTION)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    spawn(&mut game, player, provider, Zone::Battlefield);
    let discard = put(&mut game, player, "Forest", Zone::Hand);
    let thrill = put(&mut game, player, "Thrill of Possibility", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: thrill });
    let object = game.object_ref(discard);
    act(&mut game, Action::ChooseAdditionalCost { object });
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
    let own = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let splinters = put(&mut game, player, "Bone Splinters", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: splinters });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    let object = game.object_ref(own);
    act(&mut game, Action::ChooseAdditionalCost { object });
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert_eq!(game.object_view(own).zone, Zone::Graveyard);
    let victim = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let shock = put(&mut game, opponent, "Shock", Zone::Hand);
    act(&mut game, Action::Pass);
    cast(&mut game, shock, Some(Target::Card(victim)));
    settle(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
}

#[test]
fn replacement_sacrifice_keeps_the_original_destruction_cause() {
    let provider = named("Hill Giant");
    let _rules = fixture_rules::activate(&[(provider, &PROTECTION)]);
    let protected = Player::P1;
    let opponent = protected.other();
    let mut game = scenario(protected);
    spawn(&mut game, protected, provider, Zone::Battlefield);
    let land = put(&mut game, protected, "Forest", Zone::Battlefield);
    let aura = put(&mut game, protected, "Crackling Emergence", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(land)));
    settle(&mut game);
    assert_eq!(
        game.object_view(aura).attached_to,
        Some(game.object_ref(land))
    );

    let mut lethal = game.clone();
    let destroy = put(&mut game, opponent, "Murder", Zone::Hand);
    act(&mut game, Action::Pass);
    cast(&mut game, destroy, Some(Target::Card(land)));
    settle(&mut game);
    assert!(game.on_battlefield(land));
    assert!(game.on_battlefield(aura));

    let strike = put(&mut lethal, opponent, "Lightning Strike", Zone::Hand);
    act(&mut lethal, Action::Pass);
    cast(&mut lethal, strike, Some(Target::Card(land)));
    settle(&mut lethal);
    assert!(lethal.on_battlefield(land));
    assert_eq!(lethal.object_view(aura).zone, Zone::Graveyard);
}
