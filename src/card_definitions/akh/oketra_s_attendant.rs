pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    activated: &[
        ActivatedAbility::cycling(generic(2)),
        ActivatedAbility {
            cost: ActivationCost {
                exile_self: true,
                ..ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::White; 2]))
            },
            ..rustmage_card_types::engine::embalm::TEMPLATE
        },
    ],
    ..CardRules::EMPTY
};
