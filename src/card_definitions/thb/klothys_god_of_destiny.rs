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
        targets: one(TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 0,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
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
            Instruction::GainLife(PlayerSet::Controller, 2),
            Instruction::DamagePlayers(PlayerSet::Opponent, 2),
        ],
    }],
    ..CardRules::EMPTY
};
