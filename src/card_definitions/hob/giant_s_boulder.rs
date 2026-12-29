pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::scry(2)])],
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(1))
            },
            &[Instruction::AddMana(ManaProduction::any_color(1))],
        ),
        ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(generic(7))
            },
            one(TargetRule::PERMANENT),
            &[Instruction::DESTROY],
        ),
    ],
    ..CardRules::EMPTY
};
