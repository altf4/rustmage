//! Repeated board-wide removals interleaved with counter-based keyword grants.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn splendor(game: &mut Game, enchanted: Player) {
    let aura = put(game, Player::P1, "Overwhelming Splendor", Zone::Battlefield);
    game.state.objects[aura as usize].attached_to_player = Some(enchanted);
}

fn check_alternating(enchanted: Option<Player>) {
    let p = Player::P0;
    for width in [40, 171] {
        let mut game = scenario(p);
        let mut providers = Vec::new();
        let mut recipients = Vec::new();
        for _ in 0..width {
            let recipient = if let Some(player) = enchanted {
                put(&mut game, player, "Shivan Dragon", Zone::Battlefield)
            } else {
                put(&mut game, p.other(), "Forest", Zone::Battlefield)
            };
            recipients.push(recipient);
            let provider = put(&mut game, p, "Gnarlid Colony", Zone::Battlefield);
            game.add_counter(provider, CounterKind::PlusOne, 1);
            providers.push(provider);
            if let Some(player) = enchanted {
                splendor(&mut game, player);
            } else {
                put(&mut game, p, "Blood Sun", Zone::Battlefield);
            }
        }
        let size = game.state.objects.len();
        Game::take_layer_six_dependency_rows();
        Game::take_land_nonmana_rows();
        Game::take_enchanted_player_layer_rows();
        Game::limit_next_legality_check(200 * size);
        let evaluation = game
            .check_work(|| ability_evaluation::evaluate_abilities(&game))
            .unwrap_or_else(|| {
                panic!("exhausted layer budget for {width} pairs with {enchanted:?}")
            });
        let dependencies = Game::take_layer_six_dependency_rows();
        let rows = if enchanted.is_some() {
            Game::take_enchanted_player_layer_rows()
        } else {
            Game::take_land_nonmana_rows()
        };
        assert!(
            (1..=4 * size).contains(&rows),
            "{rows} removal rows for {width} pairs"
        );
        assert!(
            (1..=4 * size).contains(&dependencies),
            "{dependencies} dependency rows for {width} pairs"
        );
        for id in providers {
            let layer = &evaluation.result.objects[id as usize];
            assert_eq!(layer.printed, enchanted != Some(p));
            assert_eq!(
                layer.keywords.contains(Keywords::TRAMPLE),
                enchanted != Some(p)
            );
        }
        for id in recipients {
            let layer = &evaluation.result.objects[id as usize];
            assert!(!layer.printed);
            assert_eq!(layer.printed_mana, enchanted.is_none());
            assert!(
                !layer
                    .keywords
                    .intersects(Keywords::FLYING.union(Keywords::TRAMPLE))
            );
        }
    }
}

#[test]
fn repeated_blood_suns_share_land_removal_across_counter_grants() {
    check_alternating(None);
}

#[test]
fn repeated_splendors_share_opposing_removal_across_counter_grants() {
    check_alternating(Some(Player::P1));
}

#[test]
fn repeated_splendors_suppress_their_seats_counter_providers() {
    check_alternating(Some(Player::P0));
}

#[test]
fn only_counter_grants_after_the_last_splendor_survive() {
    let p = Player::P0;
    let mut game = scenario(p);
    let target = put(&mut game, p, "Shivan Dragon", Zone::Battlefield);
    game.add_counter(target, CounterKind::PlusOne, 1);
    splendor(&mut game, p);
    put(&mut game, p, "Training Regimen", Zone::Battlefield);
    assert!(game.keywords(target).contains(Keywords::TRAMPLE));
    splendor(&mut game, p);
    assert!(!game.keywords(target).contains(Keywords::TRAMPLE));
    put(&mut game, p, "Training Regimen", Zone::Battlefield);
    assert!(game.keywords(target).contains(Keywords::TRAMPLE));
    assert!(!game.keywords(target).contains(Keywords::FLYING));
}

#[test]
fn a_loss_of_flying_keeps_reach_and_a_newer_grant_can_restore_flying() {
    use rustmage_core::cards::authored::CardRules;
    const GRANT: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::CounterKeywords(
                CounterGrant::plus_one(Keywords::FLYING.union(Keywords::REACH)),
            )],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &GRANT)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let target = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    game.add_counter(target, CounterKind::PlusOne, 1);
    let check = |game: &Game, flying: bool| {
        let evaluation = ability_evaluation::evaluate_abilities(game);
        for keywords in [
            game.keywords(target),
            evaluation.result.objects[target as usize].keywords,
        ] {
            assert!(keywords.contains(Keywords::REACH));
            assert_eq!(keywords.contains(Keywords::FLYING), flying);
        }
    };
    spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
    check(&game, true);
    let coils = put(&mut game, p, "Tightening Coils", Zone::Hand);
    cast(&mut game, coils, Some(Target::Card(target)));
    settle(&mut game);
    check(&game, false);
    let later = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
    check(&game, true);
    game.move_object(later, Zone::Graveyard);
    check(&game, false);
}

#[test]
fn an_earlier_kwende_sees_the_later_counter_grant_only_during_its_controllers_turn() {
    for p in [Player::P0, Player::P1] {
        let mut game = scenario(p);
        put(&mut game, p, "Kwende, Pride of Femeref", Zone::Battlefield);
        let target = put(&mut game, p, "Hill Giant", Zone::Battlefield);
        game.add_counter(target, CounterKind::PlusOne, 1);
        let both = Keywords::FIRST_STRIKE.union(Keywords::DOUBLE_STRIKE);
        assert!(!game.keywords(target).intersects(both));
        put(&mut game, p, "Inspiring Paladin", Zone::Battlefield);
        assert!(game.keywords(target).contains(both));
        game.state.active = p.other();
        assert!(!game.keywords(target).intersects(both));
    }
}
