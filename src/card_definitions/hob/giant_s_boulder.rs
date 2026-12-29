pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::scry(2)])],
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(1)),
            &[Instruction::AddMana(ManaProduction::any_color(1))],
        ),
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(generic(7)).with_self_sacrifice(),
            one(TargetRule::PERMANENT),
            &[Instruction::DESTROY],
        ),
    ],
    ..CardRules::EMPTY
};
