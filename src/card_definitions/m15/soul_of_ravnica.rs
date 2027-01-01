const COST: ActivationCost =
    ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Blue; 2]));
const DRAW: &[Instruction] = &[Instruction::Draw(
    PlayerSet::Controller,
    AmountValue::Stat(StatValue::Colors(CountFilter::controlled(0))),
)];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::FLYING,
    activated: &[
        ActivatedAbility::untargeted(COST, DRAW),
        ActivatedAbility {
            origin: ActivationOrigin::Graveyard,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    exile_self: true,
                    ..COST
                },
                DRAW,
            )
        },
    ],
    ..CardRules::EMPTY
};
