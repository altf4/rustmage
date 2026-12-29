// Direct typed behavior from the pinned Oracle and XMage sources.

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::dies(&[
        Instruction::may_pay(
            &[ResolutionCost::mana(ManaCost::with_symbols(
                1,
                &[ChoiceColor::White],
            ))],
            1,
        ),
        Instruction::create_tokens(Card::from_catalogue_id(5256), 2),
    ])],
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(generic(2))
            },
            &[Instruction::gain_life(3)],
        ),
        ActivatedAbility::equip(generic(2)),
    ],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(2, 0)],
    }],
    ..CardRules::EMPTY
};
