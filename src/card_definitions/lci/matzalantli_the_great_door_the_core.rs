// Direct typed behavior from the paired Oracle and XMage sources.
const ACTIVATION: ActivatedAbility =
    ActivatedAbility::tap(&[Instruction::draw(1), Instruction::discard(1)]);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ACTIVATION,
        ActivatedAbility {
            guard: ActivationGuard::at_least(StatValue::GraveyardPermanentTypes, 4),
            ..ActivatedAbility::untargeted(
                ActivationCost::mana_and_tap(generic(4)),
                &[Instruction::TransformSource],
            )
        },
    ],
    extras: &CardExtras::TRANSFORMING,
    ..CardRules::EMPTY
};
