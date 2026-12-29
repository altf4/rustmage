const ACTIVATION: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    keywords: Keywords::HEXPROOF,
    activated: &[ActivatedAbility {
        cost: ActivationCost::TAP,
        program: &[Instruction::AddMana(ManaProduction::any_color(3))],
        ..ACTIVATION
    }],
    triggers: &[TriggeredAbility::enters(&[Instruction::sacrifice(
        PlayerSet::Controller,
        SacrificeFilter::LAND,
        2,
    )])],
    ..CardRules::EMPTY
};
