// Direct typed behavior from Oracle and the pinned XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING.union(Keywords::FLASH),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(
            1,
            TargetRule::Union(&[TargetRule::OTHER_CREATURE, TargetRule::SPELL]),
        ),
        program: &[Instruction::AirbendTargets],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(8)),
        &[Instruction::WaterbendCost(8), Instruction::TransformSource],
    )],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
