pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::INDESTRUCTIBLE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::SourceNoncreatureBelowDevotion {
            colors: 8 | 16,
            minimum: 7,
        }],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Main1,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: one(TargetRule::graveyard(0, TargetRelation::Any)),
        program: &[
            Instruction::IfTargetCardKinds {
                group: 0,
                kinds: 2,
                skip: 3,
            },
            Instruction::ExileGraveTargets,
            Instruction::AddMana(ManaProduction::Choice {
                mask: 8 | 16,
                amount: 1,
            }),
            Instruction::Skip(3),
            Instruction::ExileGraveTargets,
            Instruction::gain_life(2),
            Instruction::damage_players(PlayerSet::Opponent, 2),
        ],
    }],
    ..CardRules::EMPTY
};
