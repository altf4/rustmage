//! Aether Revolt's attached artifact-copy receipt and independent name check.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const PRODUCTION: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Object {
        zone: TargetZone::Battlefield,
        kinds: 16,
        relation: 0,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    }))),
    aura: Some(AuraSpec {
        kinds: 16,
        relation: 0,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        },
    }),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateCopyToken {
            subject: Subject::Attached,
            amount: 1,
        }],
    }],
    ..CardRules::EMPTY
};

fn aura_card() -> Card {
    Card::from_name("Pacifism").unwrap()
}

fn start_production(game: &mut Game, player: Player, target: CardId) -> CardId {
    let aura = spawn(game, player, aura_card(), Zone::Hand);
    cast(game, aura, Some(Target::Card(target)));
    settle(game);
    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
    aura
}

#[test]
fn a_copied_artifact_can_supply_the_eighth_object_of_a_matching_name() {
    let _rules = fixture_rules::activate(&[(aura_card(), &PRODUCTION)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let copies: Vec<_> = (0..7)
        .map(|_| put(&mut game, player, "Mind Stone", Zone::Battlefield))
        .collect();
    start_production(&mut game, player, copies[0]);
    settle(&mut game);
    let token = game.controlled_token_ids(player).next().unwrap();
    assert_eq!(game.object_view(token).name, "Mind Stone");
    assert_eq!(game.outcome(), Some(Outcome::Winner(player)));
}
