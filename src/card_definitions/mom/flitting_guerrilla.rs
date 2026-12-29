const CREATURE_OR_BATTLE: TargetRule = TargetRule::in_your_graveyard(1 | BATTLE_KIND);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::Mill(PlayerSet::Each, MillAmount::Fixed(2)),
                Instruction::MayExileDepartedSource { skip: 1 },
                Instruction::ExileDepartedSourceReflexive { ability: 1 },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(CREATURE_OR_BATTLE),
            program: &[Instruction::TopLibrary],
        },
    ],
    ..CardRules::EMPTY
};
