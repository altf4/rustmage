// Direct typed behavior from the paired Oracle and XMage sources.
const ACTIVATION: ActivatedAbility =
    ActivatedAbility::tap(&[Instruction::draw(1), Instruction::discard(1)]);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ACTIVATION,
        ActivatedAbility {
            guard: ActivationGuard::at_least(StatValue::GraveyardPermanentTypes, 4),
            cost: ActivationCost {
                generic: 4,
                mana_component: true,
                ..ACTIVATION.cost
            },
            program: &[Instruction::TransformSource],
            ..ACTIVATION
        },
    ],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
