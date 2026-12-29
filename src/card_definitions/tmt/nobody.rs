// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(
            1,
            TargetRule::Object(ObjectTarget {
                kinds: ARTIFACT_KIND,
                other: true,
                ..ObjectTarget::YOURS
            }),
        ),
        program: &[Instruction::RETURN_TO_HAND, Instruction::scry(1)],
    }],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(1, &[ChoiceColor::Blue, ChoiceColor::Red]),
            ManaCost::with_symbols(1, &[ChoiceColor::Blue; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
