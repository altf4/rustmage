pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ManaSpentForSpell,
        &[Instruction::COPY_SPELL],
    )],
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::Tagged {
            production: &ManaProduction::any_color(1),
            quality: &ManaQuality {
                restriction: ManaRestriction::Unrestricted,
                spell_bonus: ManaSpellBonus::CopyInstantSorcery,
                retention: ManaRetention::Step,
            },
        },
    )])],
    ..CardRules::EMPTY
};
