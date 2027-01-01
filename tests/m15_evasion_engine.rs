//! Declaration and blocking use live abilities, land types and colors.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::engine::temporary_copy::CopyDeadline;
use rustmage_core::{cards::*, engine::*};

const WALK: StaticAbilityGroup = StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::Landwalk(BasicLandType::Island)],
};
const WALKER: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    static_groups: &[WALK],
    ..CardRules::EMPTY
};
const RESTRICTION: StaticAbilityGroup = StaticAbilityGroup {
    line: 2,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::AttackersRequireFlyingOrIslandwalk],
};
const LEVIATHAN: CardRules = CardRules {
    effect: Effect::Creature(8, 8),
    static_groups: &[
        WALK,
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Type,
            fragments: &[StaticAbilityFragment::AllLandsGainBasicType(
                BasicLandType::Island,
            )],
        },
        RESTRICTION,
    ],
    ..CardRules::EMPTY
};
const INTIMIDATE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Intimidate],
    }],
    ..CardRules::EMPTY
};

fn attackers(game: &mut Game) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
}

fn blockers(game: &mut Game, attacker: CardId) {
    attackers(game);
    act(game, Action::Attack { card: attacker });
    act(game, Action::FinishAttackers);
    act(game, Action::Pass);
    act(game, Action::Pass);
    assert_eq!(game.state.pending, Pending::Blockers);
}

#[test]
fn islandwalk_qualifies_without_an_island_but_checks_the_defending_lands_at_blocks() {
    let _rules =
        fixture_rules::activate(&[(Card::GrizzlyBears, &WALKER), (Card::HillGiant, &LEVIATHAN)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let attacker = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let source = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
        let blocker = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        put(&mut game, player, "Island", Zone::Battlefield);
        blockers(&mut game, attacker);
        let block = Action::Block { blocker, attacker };
        let mut empty = game.clone();
        act(&mut empty, block.clone());
        let land = put(&mut game, player.other(), "Forest", Zone::Battlefield);
        reject(&mut game, block.clone());
        let mut removed = game.clone();
        removed.move_object(source, Zone::Exile);
        assert!(!removed.has_subtype(land, "Island"));
        act(&mut removed, block.clone());
        game.remove_abilities_exact(
            &[game.object_ref(attacker)],
            game.object_ref(source),
            player.other(),
            AnimationDuration::EndOfTurn,
        );
        act(&mut game, block);
    }
}

#[test]
fn the_attack_gate_covers_every_defender_and_ends_on_ability_loss() {
    let _rules =
        fixture_rules::activate(&[(Card::GrizzlyBears, &WALKER), (Card::HillGiant, &LEVIATHAN)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let flyer = put(&mut game, p, "Healer's Hawk", Zone::Battlefield);
    let copy = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    game.apply_temporary_copy(
        game.object_ref(copy),
        CopyRecipe::new(Card::GrizzlyBears),
        CopyDeadline::EndOfTurn,
    );
    let compulsory = put(&mut game, p, "Juggernaut", Zone::Battlefield);
    let land = put(&mut game, p.other(), "Mountain", Zone::Battlefield);
    let battle = put(&mut game, p, "@fixture/siege-front", Zone::Battlefield);
    game.add_counter(battle, CounterKind::Defense, 6);
    game.set_battle_protector(game.object_ref(battle), p.other());
    let walker = put(
        &mut game,
        p.other(),
        "Chandra, Awakened Inferno",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 6);
    let battle = game.object_ref(battle);
    let walker = game.object_ref(walker);
    attackers(&mut game);
    let routes = |card| {
        [
            Action::Attack { card },
            Action::AttackBattle {
                card,
                defender: battle,
            },
            Action::AttackPlaneswalker {
                card,
                defender: walker,
            },
        ]
    };
    let menu = game.legal_actions();
    assert!(menu.contains(&Action::FinishAttackers));
    for card in [source, flyer, copy] {
        for action in routes(card) {
            assert!(menu.contains(&action), "{action:?}");
        }
    }
    for action in routes(compulsory) {
        reject(&mut game, action);
    }
    let mut stripped = game.clone();
    stripped.remove_abilities_exact(
        &[stripped.object_ref(source)],
        stripped.object_ref(flyer),
        p,
        AnimationDuration::EndOfTurn,
    );
    assert!(stripped.has_subtype(land, "Island"));
    reject(&mut stripped, Action::FinishAttackers);
    act(&mut stripped, Action::Attack { card: compulsory });
    act(&mut stripped, Action::FinishAttackers);

    game.remove_abilities_exact(
        &[game.object_ref(copy), game.object_ref(flyer)],
        game.object_ref(source),
        p,
        AnimationDuration::EndOfTurn,
    );
    reject(&mut game, Action::Attack { card: copy });
    reject(&mut game, Action::Attack { card: flyer });
}

#[test]
fn intimidate_requires_a_shared_live_color_or_an_artifact_creature() {
    let goblin = Card::from_name("Goblin Piker").unwrap();
    let _rules = fixture_rules::activate(&[(goblin, &INTIMIDATE)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let attacker = spawn(&mut game, p, goblin, Zone::Battlefield);
    let other = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let same = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let artifact = put(&mut game, p.other(), "Ornithopter", Zone::Battlefield);
    blockers(&mut game, attacker);
    let block = |blocker| Action::Block { blocker, attacker };
    reject(&mut game, block(other));
    act(&mut game.clone(), block(same));
    act(&mut game.clone(), block(artifact));
    game.set_color_effects(
        &[attacker],
        colors::GREEN | colors::BLUE,
        AnimationDuration::EndOfTurn,
    );
    reject(&mut game, block(same));
    act(&mut game.clone(), block(other));
    game.set_color_effects(&[attacker, other], 0, AnimationDuration::EndOfTurn);
    reject(&mut game, block(other));
    act(&mut game.clone(), block(artifact));
    game.remove_abilities_exact(
        &[game.object_ref(attacker)],
        game.object_ref(other),
        p.other(),
        AnimationDuration::EndOfTurn,
    );
    act(&mut game, block(other));
}

#[test]
fn multiple_attack_restrictions_and_walkers_share_land_and_provider_checks() {
    const GATE: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[RESTRICTION],
        ..CardRules::EMPTY
    };
    let fixture = Card::from_name("Mind Stone").unwrap();
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &WALKER), (fixture, &GATE)]);
    let p = Player::P1;
    for (sources, width) in [(40, 40), (171, 40), (40, 171), (171, 171)] {
        let mut game = scenario(p);
        for _ in 0..sources {
            spawn(&mut game, p.other(), fixture, Zone::Battlefield);
        }
        let blocker = put(&mut game, p.other(), "Healer's Hawk", Zone::Battlefield);
        let creatures: Vec<_> = (0..width)
            .map(|_| spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield))
            .collect();
        let island = put(&mut game, p.other(), "Island", Zone::Battlefield);
        for has_island in [true, false] {
            Game::take_flying_attack_provider_rows();
            Game::limit_next_legality_check(300 * game.state.objects.len());
            game.check_work(|| {
                ability_evaluation::during_visit(&game, || {
                    for &creature in &creatures {
                        assert!(game.can_declare_attacker(p, creature));
                        assert_eq!(game.can_block_pair(blocker, creature), !has_island);
                    }
                });
            })
            .expect("combat must reuse the declaration and subtype indexes");
            assert_eq!(Game::take_flying_attack_provider_rows(), sources);
            if has_island {
                game.move_object(island, Zone::Exile);
            }
        }
    }
}

#[test]
fn printed_islandwalkers_can_attack_through_the_leviathan_without_a_defending_land() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &LEVIATHAN)]);
    let mut game = scenario(Player::P0);
    put(&mut game, Player::P1, "Hill Giant", Zone::Battlefield);
    let squid = spawn(
        &mut game,
        Player::P0,
        Card::from_catalogue_id(15991),
        Zone::Battlefield,
    );
    let turtle = put(
        &mut game,
        Player::P0,
        "Meandering Towershell",
        Zone::Battlefield,
    );
    attackers(&mut game);
    let actions = game.legal_actions();
    for card in [squid, turtle] {
        assert!(actions.contains(&Action::Attack { card }), "{card:?}");
        act(&mut game, Action::Attack { card });
    }
}
