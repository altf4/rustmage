pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::TAP,
            program: &[Instruction::AddMana(ManaProduction::colored(
                ChoiceColor::Green,
                1,
            ))],
            ..ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Green]))
            },
            program: &[Instruction::Discover(AmountValue::Fixed(4))],
            sorcery: true,
            ..ABILITY
        },
    ],
    ..CardRules::EMPTY
};

const ABILITY: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);
