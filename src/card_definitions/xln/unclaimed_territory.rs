const MANA_ABILITY: ActivatedAbility = ActivatedAbility::tap(&[]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::CreatureType),
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            program: &[Instruction::AddMana(ManaProduction::colorless(1))],
            ..MANA_ABILITY
        },
        ActivatedAbility {
            program: &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::any_color(1),
                quality: &ManaQuality::restricted(ManaRestriction::ChosenCreatureSpell),
            })],
            ..MANA_ABILITY
        },
    ],
    ..CardRules::EMPTY
};
