const COST: ActivationCost =
    ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Black; 2]));
const RETURN: ActivatedAbility = ActivatedAbility::battlefield(
    COST,
    TargetPlan::up_to(3, TargetRule::in_your_graveyard(CREATURE_KIND)),
    &[Instruction::RETURN_TO_HAND],
);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::DEATHTOUCH,
    activated: &[
        RETURN,
        ActivatedAbility {
            origin: ActivationOrigin::Graveyard,
            cost: ActivationCost {
                exile_self: true,
                ..COST
            },
            ..RETURN
        },
    ],
    ..CardRules::EMPTY
};
