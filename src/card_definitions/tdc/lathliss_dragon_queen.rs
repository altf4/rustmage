// Direct typed behavior, reviewed against the pinned M19 Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::other_enters_you(EntryPredicate::nontoken_subtypes(&["Dragon"])),
        &[Instruction::create_tokens(Card(5288), 1)],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Red])),
        &[Instruction::grow_group(
            BattlefieldGroup::Matching(&[BattlefieldFilter {
                subtype: Some("Dragon"),
                ..BattlefieldFilter::YOURS
            }]),
            1,
            0,
        )],
    )],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
