// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 10),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfTurnedFaceUp,
        &[
            Instruction::grant_group(BattlefieldGroup::YOUR_CREATURES, Keywords::HEXPROOF),
            Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::UNTAP,
            ),
        ],
    )],
    extras: &CardExtras {
        disguise: Some(DisguiseSpec::fixed(ManaCost::with_symbols(
            2,
            &[ChoiceColor::White],
        ))),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
