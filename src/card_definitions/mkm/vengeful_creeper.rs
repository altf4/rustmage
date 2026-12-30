pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfTurnedFaceUp,
        targets: one(TargetRule::opposing_permanent(
            ARTIFACT_KIND | ENCHANTMENT_KIND,
        )),
        program: &[Instruction::DESTROY],
    }],
    extras: &CardExtras {
        disguise: Some(DisguiseSpec::fixed(ManaCost::with_symbols(
            5,
            &[ChoiceColor::Green],
        ))),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
