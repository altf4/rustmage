const TAP: ActivatedAbility = ActivatedAbility::TAP_COLORLESS;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        TAP,
        ActivatedAbility {
            program: &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::Fixed([0, 1, 0, 0, 0, 0]),
                quality: &ManaQuality {
                    restriction: ManaRestriction::CreatureSpells,
                    spell_bonus: ManaSpellBonus::None,
                    retention: ManaRetention::Step,
                },
            })],
            ..TAP
        },
        ActivatedAbility {
            guard: ActivationGuard::SubtypeEnteredUnderYourControl(&[
                "Bird", "Frog", "Otter", "Rat",
            ]),
            cost: ActivationCost {
                colored: [0, 1, 0, 0, 0, 0],
                mana_component: true,
                ..TAP.cost
            },
            program: &[Instruction::surveil(2)],
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
