// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::draw(1),
        Instruction::ChooseColor,
        Instruction::SetColors {
            subject: Subject::Source,
            colors: ColorValue::Chosen,
            duration: AnimationDuration::Permanent,
        },
    ])],
    activated: &[ActivatedAbility {
        guard: ActivationGuard::ControlColorsAtLeast(5),
        ..ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(3))
            },
            &[Instruction::draw(1)],
        )
    }],
    ..CardRules::EMPTY
};
