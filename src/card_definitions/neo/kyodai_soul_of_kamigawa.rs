pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Object(ObjectTarget {
            other: true,
            ..ObjectTarget::ANY
        })),
        program: &[Instruction::GrantKeywordsWhileSourceControlled(
            Keywords::INDESTRUCTIBLE,
        )],
    }],
    keywords: Keywords::FLASH.union(Keywords::FLYING),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            colored: [1, 1, 1, 1, 1, 0],
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::grow(Subject::Source, 5, 5)],
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        sorcery: false,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
