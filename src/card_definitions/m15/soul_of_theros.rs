const COST: ActivationCost =
    ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::White; 2]));
const BLESSING: &[Instruction] = &[Instruction::affect_group(
    BattlefieldGroup::YOUR_CREATURES,
    BattlefieldGroupEffect::Modify {
        power: 2,
        toughness: 2,
        amount: AmountValue::Fixed(1),
        keywords: Keywords::FIRST_STRIKE.union(Keywords::LIFELINK),
    },
)];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::VIGILANCE,
    activated: &[
        ActivatedAbility::untargeted(COST, BLESSING),
        ActivatedAbility {
            origin: ActivationOrigin::Graveyard,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    exile_self: true,
                    ..COST
                },
                BLESSING,
            )
        },
    ],
    ..CardRules::EMPTY
};
