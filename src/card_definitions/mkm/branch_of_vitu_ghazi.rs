pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfTurnedFaceUp,
        &[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::any_color(2),
            quality: &ManaQuality {
                restriction: ManaRestriction::Unrestricted,
                spell_bonus: ManaSpellBonus::None,
                retention: ManaRetention::Turn,
            },
        })],
    )],
    activated: &[ActivatedAbility::TAP_COLORLESS],
    extras: &CardExtras {
        disguise: Some(DisguiseSpec::fixed(generic(3))),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
