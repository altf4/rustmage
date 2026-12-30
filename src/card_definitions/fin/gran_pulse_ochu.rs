// Sample the controller's permanent card count once as the activation resolves.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::DEATHTOUCH,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(8)),
        &[Instruction::Grow {
            subject: Subject::Source,
            amount: AmountValue::Stat(StatValue::Count(CountFilter::in_your_graveyard(
                PERMANENT_KINDS,
            ))),
            power: 1,
            toughness: 1,
        }],
    )],
    ..CardRules::EMPTY
};
