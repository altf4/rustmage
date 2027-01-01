const SHIELD: &[Instruction] = &[
    Instruction::ChooseColor,
    Instruction::PreventChosenColorDamageToTargetsThisTurn,
];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::White])),
            one(TargetRule::OTHER_CREATURE),
            SHIELD,
        ),
        ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::with_symbols(
                5,
                &[ChoiceColor::White, ChoiceColor::White],
            )),
            one(TargetRule::Union(&[
                TargetRule::PLAYER,
                TargetRule::PLANESWALKER,
            ])),
            SHIELD,
        ),
    ],
    ..CardRules::EMPTY
};
