use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const CREATURE: SacrificeFilter = SacrificeFilter {
    keywords: Keywords::NONE,
    source_only: false,
    kinds: 1,
    nonland: false,
    other: false,
    tokens: None,
    artifact_enchantment_or_token: false,
    subtype: None,
};
const END: TriggerCondition = TriggerCondition::AtStep {
    step: TriggerStep::End,
    relation: CastRelation::You,
    guard: StepGuard::Always,
};
const COPY: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: END,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::SacrificeCreatureCost {
                    except_subtype: Some("Demon"),
                },
                players: PlayerSet::Controller,
                amount: 1,
                optional_skip: None,
                filter: CREATURE,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::MovedCount,
                minimum: 1,
                skip: 1,
            },
            Instruction::CreateCopyToken {
                subject: Subject::Source,
                amount: 1,
            },
        ],
    }],
    ..CardRules::EMPTY
};
const OFFER: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::SacrificeCreatureCost {
                    except_subtype: None,
                },
                players: PlayerSet::Opponent,
                amount: 1,
                optional_skip: Some(0),
                filter: CREATURE,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::MovedCount,
                minimum: 1,
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::GainLife(PlayerSet::Controller, 4),
        ],
    ),
    ..CardRules::EMPTY
};

fn demon(game: &mut Game, id: CardId) {
    game.add_characteristics_to(
        &[game.object_ref(id)],
        CharacteristicAddition {
            card_types: 0,
            creature_types: &["Demon"],
            colors: 0,
            duration: AnimationDuration::Permanent,
        },
    );
}
fn pay_sacrifice(game: &mut Game, id: CardId) {
    let object = game.object_ref(id);
    act(game, Action::ChooseEffectObject { object });
    settle(game);
}
fn begin_trigger(game: &mut Game) {
    game.begin_step(Step::End);
    game.prepare_triggers();
    act(game, Action::Pass);
    act(game, Action::Pass);
}
#[test]
fn mandatory_sacrifice_uses_live_excluded_subtype_and_can_copy_the_departed_source() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &COPY)]);
    let p = Player::P0;
    let mut root = scenario(p);
    let source = put(&mut root, p, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut root, p, "Bear Cub", Zone::Battlefield);
    demon(&mut root, other);
    let mut empty = root.clone();
    demon(&mut empty, source);
    begin_trigger(&mut empty);
    settle(&mut empty);
    assert!(empty.observe(p).objects.iter().all(|o| !o.is_token()));
    begin_trigger(&mut root);
    let excluded = root.object_ref(other);
    reject(&mut root, Action::ChooseEffectObject { object: excluded });
    reject(&mut root, Action::DeclineEffectPayment);
    pay_sacrifice(&mut root, source);
    assert_eq!(root.object_view(source).zone, Zone::Graveyard);
    let tokens: Vec<_> = root
        .observe(p)
        .objects
        .into_iter()
        .filter(|o| o.zone == Zone::Battlefield && o.is_token())
        .collect();
    assert_eq!(tokens.len(), 1);
    assert_eq!(tokens[0].card, Card::GrizzlyBears);
}
#[test]
fn only_the_opponent_can_pay_and_declining_or_lacking_a_creature_runs_the_fallback() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &OFFER)]);
    let p = Player::P1;
    let mut root = scenario(p);
    let own = put(&mut root, p, "Bear Cub", Zone::Battlefield);
    let offer = put(&mut root, p, "Divination", Zone::Hand);
    let mut empty = root.clone();
    cast(&mut empty, offer, None);
    settle(&mut empty);
    assert_eq!(empty.state.players[p.index()].life, 24);

    let victim = put(&mut root, p.other(), "Hill Giant", Zone::Battlefield);
    cast(&mut root, offer, None);
    act(&mut root, Action::Pass);
    act(&mut root, Action::Pass);
    assert_eq!(root.actor(), Some(p.other()));
    let invalid = root.object_ref(own);
    reject(&mut root, Action::ChooseEffectObject { object: invalid });
    let mut decline = root.clone();
    act(&mut decline, Action::DeclineEffectPayment);
    settle(&mut decline);
    assert_eq!(decline.state.players[p.index()].life, 24);
    assert_eq!(decline.object_view(victim).zone, Zone::Battlefield);
    pay_sacrifice(&mut root, victim);
    assert_eq!(root.state.players[p.index()].life, 20);
    assert_eq!(root.object_view(victim).zone, Zone::Graveyard);
}
