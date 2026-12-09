//! Retained land choices, self-exile events, and opponent-controlled library returns.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const ANY: SacrificeFilter = SacrificeFilter {
    keywords: Keywords::NONE,
    source_only: false,
    kinds: 0,
    nonland: false,
    other: false,
    tokens: None,
    artifact_enchantment_or_token: false,
    subtype: None,
};
const KEEP_LANDS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::RememberPermanents {
                    require_battlefield_source: false,
                },
                players: PlayerSet::Each,
                filter: SacrificeFilter { kinds: 2, ..ANY },
                amount: 6,
                optional_skip: None,
            },
            Instruction::DestroyPermanentsExceptRemembered,
        ],
    ),
    ..CardRules::EMPTY
};
const BOUNCE_SHUFFLE: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: true,
        }),
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ReturnToHand,
                players: PlayerSet::Targeted,
                filter: ANY,
                amount: 1,
                optional_skip: None,
            },
            Instruction::ShuffleControlledNonlandsIntoOwnersLibraries(PlayerSet::Targeted),
        ],
    ),
    ..CardRules::EMPTY
};
const ON_EXILE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            subject: DepartureSubject::SelfOnly,
            destinations: &[Zone::Exile],
            ..DepartureRule::ANY
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 2)],
    }],
    ..CardRules::EMPTY
};

fn choose_card(game: &mut Game, card: CardId) {
    let object = game.object_ref(card);
    act(game, Action::ChooseEffectObject { object });
}

#[test]
fn each_player_keeps_up_to_six_lands_before_other_permanents_are_destroyed_together() {
    let _rules = fixture_rules::activate(&[(Card::LightningBolt, &KEEP_LANDS)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let mine: Vec<_> = (0..7)
        .map(|_| spawn(&mut game, p, Card::Forest, Zone::Battlefield))
        .collect();
    let theirs = spawn(&mut game, p.other(), Card::Forest, Zone::Battlefield);
    let bear = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
    let immune = spawn(&mut game, p.other(), Card::HillGiant, Zone::Battlefield);
    game.state.objects[immune as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
    let spell = spawn(&mut game, p, Card::LightningBolt, Zone::Hand);
    cast(&mut game, spell, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(p));
    for bad in [theirs, bear] {
        let action = Action::ChooseEffectObject {
            object: game.object_ref(bad),
        };
        reject(&mut game, action);
    }
    let before = game.snapshot();
    for &land in &mine[..6] {
        choose_card(&mut game, land);
    }
    assert_eq!(game.actor(), Some(p.other()));
    let choice = game.observe(p.other()).effect_choice.unwrap();
    assert_eq!(choice.selected[p.index()].len(), 6);
    assert_eq!(game.object_view(mine[6]).zone, Zone::Battlefield);
    let mut indexed = game.clone();
    let keep = Action::ChooseEffectObject {
        object: game.object_ref(theirs),
    };
    let index = game
        .legal_actions()
        .iter()
        .position(|a| a == &keep)
        .unwrap();
    act(&mut game, keep);
    indexed
        .apply_index(p.other(), indexed.revision(), index)
        .unwrap();
    assert_eq!(game.snapshot(), indexed.snapshot());
    settle(&mut game);
    for &land in &mine[..6] {
        assert_eq!(game.object_view(land).zone, Zone::Battlefield);
    }
    for dead in [mine[6], bear] {
        assert_eq!(game.object_view(dead).zone, Zone::Graveyard);
    }
    assert_eq!(game.object_view(theirs).zone, Zone::Battlefield);
    assert_eq!(game.object_view(immune).zone, Zone::Battlefield);
    indexed.restore(&before).unwrap();
    for &land in &mine[1..] {
        choose_card(&mut indexed, land);
    }
    choose_card(&mut indexed, theirs);
    settle(&mut indexed);
    assert_eq!(indexed.object_view(mine[0]).zone, Zone::Graveyard);
}

#[test]
fn opponent_can_return_a_land_and_each_owner_gets_only_their_shuffled_nonlands() {
    let _rules = fixture_rules::activate(&[(Card::LightningBolt, &BOUNCE_SHUFFLE)]);
    let p = Player::P0;
    let foe = p.other();
    let mut game = scenario(p);
    let land = spawn(&mut game, foe, Card::Forest, Zone::Battlefield);
    let land_stays = spawn(&mut game, foe, Card::Forest, Zone::Battlefield);
    let opposing = spawn(&mut game, foe, Card::GrizzlyBears, Zone::Battlefield);
    let stolen = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    let mine = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
    game.record_fixed_control_batch([(game.object_ref(stolen), foe)]);
    let spell = spawn(&mut game, p, Card::LightningBolt, Zone::Hand);
    cast(&mut game, spell, Some(Target::Player(foe)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(foe));
    let wrong = Action::ChooseEffectObject {
        object: game.object_ref(mine),
    };
    reject(&mut game, wrong);
    let mut bounce_foreign = game.clone();
    choose_card(&mut game, land);
    settle(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Hand);
    for (owner, id) in [(p, stolen), (foe, opposing)] {
        assert_eq!(game.object_view(id).zone, Zone::Library);
        assert!(game.state.players[owner.index()].library.contains(&id));
    }
    for id in [mine, land_stays] {
        assert_eq!(game.object_view(id).zone, Zone::Battlefield);
    }
    choose_card(&mut bounce_foreign, stolen);
    settle(&mut bounce_foreign);
    assert_eq!(bounce_foreign.object_view(stolen).zone, Zone::Hand);
    assert_eq!(bounce_foreign.object_view(stolen).owner, p);
    assert_eq!(bounce_foreign.object_view(land).zone, Zone::Battlefield);
}

#[test]
fn self_exile_matches_the_departure_destination_and_uses_last_controller() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &ON_EXILE)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let source = spawn(&mut game, p.other(), Card::HillGiant, Zone::Battlefield);
    game.record_fixed_control_batch([(game.object_ref(source), p)]);
    let mut bounce = game.clone();
    bounce.move_object(source, Zone::Hand);
    assert!(bounce.state.pending_triggers.is_empty());
    game.move_object(source, Zone::Exile);
    assert_eq!(game.state.pending_triggers.len(), 1);
    assert_eq!(game.state.pending_triggers[0].controller, p);
}
