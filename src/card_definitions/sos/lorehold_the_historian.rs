// Direct Oracle and official release-note behavior; the pinned XMage card class is absent.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING.union(Keywords::HASTE),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::HandMiracle {
            filter: CastFilter::InstantSorcery,
            ability: 1,
        }],
    }],
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::Upkeep,
                relation: CastRelation::Opponent,
                guard: StepGuard::Always,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::discard_up_to_draw(1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::Granted(&TriggerCondition::Reflexive),
            targets: TargetPlan::NONE,
            program: &[Instruction::OfferMiracleCast(generic(2))],
        },
    ],
    ..CardRules::EMPTY
};
