const TAP: ActivatedAbility = ActivatedAbility::TAP_COLORLESS;

const GRAVEYARD: TargetRule = TargetRule::in_your_graveyard(0);

const fn subtype(predicate: &'static TargetPredicate) -> TargetRule {
    TargetRule::Filtered {
        base: &GRAVEYARD,
        predicate,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        TAP,
        ActivatedAbility {
            program: &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::Fixed([0, 0, 1, 0, 0, 0]),
                quality: &ManaQuality {
                    restriction: ManaRestriction::CreatureSpells,
                    spell_bonus: ManaSpellBonus::None,
                    retention: ManaRetention::Step,
                },
            })],
            ..TAP
        },
        ActivatedAbility {
            cost: ActivationCost {
                colored: [0, 0, 1, 0, 0, 0],
                generic: 1,
                mana_component: true,
                sacrifice: true,
                ..TAP.cost
            },
            targets: one(TargetRule::Union(&[
                subtype(&TargetPredicate::Subtype("Bat")),
                subtype(&TargetPredicate::Subtype("Lizard")),
                subtype(&TargetPredicate::Subtype("Rat")),
                subtype(&TargetPredicate::Subtype("Squirrel")),
            ])),
            program: &[Instruction::RETURN_TO_HAND],
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
