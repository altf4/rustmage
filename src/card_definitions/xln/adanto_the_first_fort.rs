const ABILITY: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);
const VAMPIRE: Card = Card::from_catalogue_id(5575);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::TAP,
            program: &[Instruction::AddMana(ManaProduction::Choice {
                mask: colors::WHITE,
                amount: 1,
            })],
            ..ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::White]))
            },
            program: &[Instruction::create_tokens(VAMPIRE, 1)],
            ..ABILITY
        },
    ],
    ..CardRules::EMPTY
};
