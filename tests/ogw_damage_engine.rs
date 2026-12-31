//! An Aura observes all actual damage dealt by its current creature.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{
        authored::{CardRules, one},
        *,
    },
    engine::*,
};

const CURSE: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::AttachedDealtDamage,
        &[Instruction::LoseLife(
            PlayerSet::EventObjectController,
            AmountValue::DamageEventAmount,
        )],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ATTACHED_CANT_BLOCK],
    }],
    ..CardRules::EMPTY
};

fn enchant(game: &mut Game, p: Player, dealer: CardId) -> CardId {
    let aura = put(game, p, "Pacifism", Zone::Hand);
    cast(game, aura, Some(Target::Card(dealer)));
    settle(game);
    aura
}

#[test]
fn a_lethal_fight_leaves_an_aura_trigger_using_the_departed_dealer() {
    let _fixture = fixture_rules::activate(&[(Card::from_name("Pacifism").unwrap(), &CURSE)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let dealer = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    let fighter = put(&mut game, p, "Colossal Dreadmaw", Zone::Battlefield);
    let aura = enchant(&mut game, p, dealer);
    let fight = put(&mut game, p, "Prey Upon", Zone::Hand);
    announce(
        &mut game,
        fight,
        &[Target::Card(fighter), Target::Card(dealer)],
    );
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.object_view(dealer).zone, Zone::Graveyard);
    assert_eq!(game.object_view(aura).zone, Zone::Graveyard);
    assert_eq!(game.state.stack.len(), 1);
    let trigger = &game.state.stack[0];
    assert_eq!(trigger.source.unwrap().id, aura);
    assert_eq!(trigger.controller, p);
    assert!(trigger.targets.is_empty());
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 20);
    assert_eq!(game.state.players[p.other().index()].life, 18);
}

#[test]
fn simultaneous_hits_use_actual_damage_and_track_only_the_original_dealer() {
    let _fixture = fixture_rules::activate(&[(Card::from_name("Pacifism").unwrap(), &CURSE)]);
    let p = Player::P0;
    let enemy = p.other();
    let mut game = scenario(p);
    let dealer = put(&mut game, enemy, "Colossal Dreadmaw", Zone::Battlefield);
    let other = put(&mut game, p, "Gigantosaurus", Zone::Battlefield);
    let protected = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    game.state.objects[protected as usize].gained_keywords = Keywords::PROTECTION_EVERYTHING;
    let aura = enchant(&mut game, p, dealer);
    let hit = DamageEvent {
        source: game.damage_source(dealer),
        target: Target::Card(protected),
        amount: 1,
        combat: true,
        preventable: true,
    };
    game.apply_damage_batch(&[hit]);
    assert!(!game.advance_replacements(false));
    assert!(game.state.pending_triggers.is_empty());
    game.apply_damage_batch(&[
        hit,
        DamageEvent {
            target: Target::Player(p),
            amount: 3,
            ..hit
        },
        DamageEvent {
            target: Target::Card(other),
            amount: 2,
            ..hit
        },
        DamageEvent {
            source: game.damage_source(other),
            target: Target::Card(dealer),
            ..hit
        },
    ]);
    assert!(!game.advance_replacements(false));
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 1);
    assert_eq!(game.object_view(protected).damage, 0);
    assert_eq!(game.object_view(other).damage, 2);
    let snapshot = game.snapshot();
    for (change, blink) in [(false, false), (true, false), (true, true)] {
        game.restore(&snapshot).unwrap();
        game.reattach_battlefield_aura(game.object_ref(aura), game.object_ref(other));
        if change {
            game.record_control(game.object_ref(dealer), p, None);
        }
        if blink {
            game.move_object(dealer, Zone::Exile);
            game.move_object(dealer, Zone::Battlefield);
            assert_eq!(game.object_view(dealer).controller, enemy);
        }
        settle(&mut game);
        assert_eq!(
            game.state.players[p.index()].life,
            if change { 12 } else { 17 }
        );
        assert_eq!(
            game.state.players[enemy.index()].life,
            if change { 20 } else { 15 }
        );
    }
}

#[test]
fn separate_hits_queue_separate_triggers_and_a_stale_dealer_cannot_trigger() {
    let _fixture = fixture_rules::activate(&[(Card::from_name("Pacifism").unwrap(), &CURSE)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let dealer = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    let aura = enchant(&mut game, p, dealer);
    let hit = DamageEvent {
        source: game.damage_source(dealer),
        target: Target::Player(p),
        amount: 2,
        combat: true,
        preventable: true,
    };
    for _ in 0..2 {
        game.apply_damage_batch(&[hit]);
        game.prepare_triggers();
        assert_eq!(game.state.stack.len(), 1);
        settle(&mut game);
    }
    assert_eq!(game.state.players[p.index()].life, 16);
    assert_eq!(game.state.players[p.other().index()].life, 16);
    game.move_object(dealer, Zone::Exile);
    game.move_object(dealer, Zone::Battlefield);
    game.reattach_battlefield_aura(game.object_ref(aura), game.object_ref(dealer));
    game.apply_damage_batch(&[hit]);
    assert!(game.state.pending_triggers.is_empty());
}

#[test]
fn damage_observers_index_dealers_once_for_wide_batches() {
    let aura = Card::from_name("Pacifism").unwrap();
    let _fixture = fixture_rules::activate(&[(aura, &CURSE)]);
    let p = Player::P0;
    for (sources, width) in [(1, 171), (40, 40), (171, 40), (171, 171)] {
        let mut game = scenario(p);
        let dealer = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
        let hit = DamageEvent {
            source: game.damage_source(dealer),
            target: Target::Player(p),
            amount: 1,
            combat: false,
            preventable: true,
        };
        for _ in 0..sources {
            let id = spawn(&mut game, p, aura, Zone::Battlefield);
            game.state.objects[id as usize].attached_to = Some(hit.source.reference);
        }
        let hits = vec![hit; width];
        let mut result = game.clone();
        Game::limit_next_legality_check(200 * (game.state.objects.len() + width));
        game.check_work(|| result.creature_damage_events(&hits))
            .unwrap_or_else(|| {
                panic!("damage observer budget exceeded for {sources} sources and {width} hits")
            });
        assert_eq!(result.state.pending_triggers.len(), sources);
        for item in &result.state.pending_triggers {
            assert_eq!(
                result.item_amount(AmountValue::DamageEventAmount, item),
                width as u128
            );
        }
    }
}
