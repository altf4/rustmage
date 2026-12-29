// Direct typed rules from the pinned Oracle and XMage sources.
const ABILITY: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::TAP,
            program: &[Instruction::AddMana(ManaProduction::any_color(2))],
            ..ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(4))
            },
            program: &[Instruction::create_tokens(
                Card::from_catalogue_id(12305),
                1,
            )],
            ..ABILITY
        },
    ],
    ..CardRules::EMPTY
};
