pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        ActivatedAbility::TAP_ANY_COLOR,
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            once_per_turn: false,
            sorcery: false,
            exhaust: false,
            cycling: false,
            targets: TargetPlan::NONE,
            program: &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::Choice {
                    mask: 31,
                    amount: 2,
                },
                quality: &ManaQuality {
                    restriction: ManaRestriction::CastFromOwnGraveyard,
                    spell_bonus: ManaSpellBonus::None,
                    retention: ManaRetention::Step,
                },
            })],
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 0,
                colored: [0, 1, 0, 0, 1, 0],
                mana_component: true,
                tap: true,
                exile_self: true,
                ..ActivationCost::ZERO
            },
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            once_per_turn: false,
            sorcery: false,
            exhaust: false,
            cycling: false,
            targets: one(TargetRule::OwnedExileWithFlashback),
            program: &[Instruction::RETURN_TO_HAND],
        },
    ],
    ..CardRules::EMPTY
};
