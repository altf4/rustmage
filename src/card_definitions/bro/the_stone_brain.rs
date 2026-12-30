pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                exile_self: true,
                ..ActivationCost::mana_and_tap(generic(2))
            },
            one(TargetRule::OPPONENT),
            &[
                Instruction::ChooseCardName { nonland: false },
                Instruction::ExileTargetNamedCardsAndReplaceHand { maximum: 4 },
            ],
        )
    }],
    ..CardRules::EMPTY
};
