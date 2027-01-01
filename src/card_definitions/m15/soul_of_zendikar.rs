const COST: ActivationCost =
    ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Green; 2]));
const BEAST: &[Instruction] = &[Instruction::create_tokens(Card(5271), 1)];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::REACH,
    activated: &[
        ActivatedAbility::untargeted(COST, BEAST),
        ActivatedAbility {
            origin: ActivationOrigin::Graveyard,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    exile_self: true,
                    ..COST
                },
                BEAST,
            )
        },
    ],
    ..CardRules::EMPTY
};
