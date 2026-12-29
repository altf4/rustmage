pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    entry: EntryTapped::Always,
    triggers: &[TriggeredAbility::dies(&[Instruction::draw(1)])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(generic(2)).with_self_sacrifice(),
        &[Instruction::AddMana(ManaProduction::Combination {
            mask: colors::ALL,
            amount: 2,
        })],
    )],
    ..CardRules::EMPTY
};
