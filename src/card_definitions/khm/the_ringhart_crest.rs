const GREEN: Mana = [0, 0, 0, 0, 1, 0];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::CreatureType),
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::Tagged {
            production: &ManaProduction::Fixed(GREEN),
            quality: &ManaQuality::restricted(ManaRestriction::ChosenTypeOrLegendaryCreatureSpell),
        },
    )])],
    ..CardRules::EMPTY
};
