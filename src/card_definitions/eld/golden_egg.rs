pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::draw(1)])],
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(1)).with_self_sacrifice(),
            &[Instruction::AddMana(ManaProduction::any_color(1))],
        ),
        ActivatedAbility::FOOD,
    ],
    ..CardRules::EMPTY
};
