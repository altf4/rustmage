// Direct typed behavior from Oracle and the pinned XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(
            1,
            TargetRule::Object(ObjectTarget {
                other: true,
                nonland: true,
                ..ObjectTarget::ANY
            }),
        ),
        program: &[Instruction::ExileUntilSourceLeaves(ExileFollowUp::None)],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(3)),
        &[
            Instruction::WaterbendCost(3),
            Instruction::SacrificeSourceOrSkip { skip: 1 },
            Instruction::scry(2),
        ],
    )],
    keywords: Keywords::FLASH,
    ..CardRules::EMPTY
};
