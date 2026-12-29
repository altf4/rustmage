// Complete Oracle: exact split mana, and a start-only live toughness guard.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(4))
            },
            &[Instruction::AddMana(ManaProduction::Combination {
                mask: colors::ALL,
                amount: 4,
            })],
        ),
        ActivatedAbility {
            guard: ActivationGuard::ControlCreatureToughnessAtLeast(4),
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    tap: true,
                    ..ActivationCost::mana(generic(4))
                },
                &[Instruction::draw(1)],
            )
        },
    ],
    ..CardRules::EMPTY
};
