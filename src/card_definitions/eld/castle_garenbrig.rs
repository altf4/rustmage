const GREEN: ActivatedAbility = ActivatedAbility::TAP_GREEN;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessControlsSubtype("Forest"),
    activated: &[
        GREEN,
        ActivatedAbility {
            cost: ActivationCost {
                generic: 2,
                colored: [0, 0, 0, 0, 2, 0],
                mana_component: true,
                ..GREEN.cost
            },
            program: &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::Fixed([0, 0, 0, 0, 6, 0]),
                quality: &ManaQuality {
                    restriction: ManaRestriction::CreatureSpellsOrActivations,
                    retention: ManaRetention::Step,
                    spell_bonus: ManaSpellBonus::None,
                },
            })],
            ..GREEN
        },
    ],
    ..CardRules::EMPTY
};
