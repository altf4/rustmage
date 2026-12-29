// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::White]))
            },
            &[
                Instruction::ExertCost,
                Instruction::create_tokens(Card(5252), 1),
            ],
        ),
        ActivatedAbility::cycling(ManaCost::with_symbols(2, &[ChoiceColor::White])),
    ],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfCycled,
        &[Instruction::grant_group(
            BattlefieldGroup::Matching(&[BattlefieldFilter {
                subtype: Some("Cat"),
                ..BattlefieldFilter::YOURS
            }]),
            Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
        )],
    )],
    ..CardRules::EMPTY
};
