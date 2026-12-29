const ABILITY: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::TAP,
            program: &[Instruction::AddMana(ManaProduction::colored(
                ChoiceColor::Black,
                1,
            ))],
            ..ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Black]))
            },
            targets: one(TargetRule::in_your_graveyard(CREATURE_KIND)),
            program: &[Instruction::RETURN_TO_HAND],
            ..ABILITY
        },
    ],
    ..CardRules::EMPTY
};
