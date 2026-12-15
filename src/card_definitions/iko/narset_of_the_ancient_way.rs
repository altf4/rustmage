const fn loyalty(change: i32, program: &'static [Instruction]) -> ActivatedAbility {
    ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            loyalty: Some(change),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program,
        sorcery: true,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        loyalty(
            1,
            &[
                Instruction::GainLife(PlayerSet::Controller, 2),
                Instruction::AddMana(ManaProduction::Tagged {
                    production: &ManaProduction::Choice {
                        mask: 1 | 2 | 8,
                        amount: 1,
                    },
                    quality: &ManaQuality {
                        restriction: ManaRestriction::NoncreatureSpell,
                        spell_bonus: ManaSpellBonus::None,
                        retention: ManaRetention::Step,
                    },
                }),
            ],
        ),
        loyalty(
            -2,
            &[
                Instruction::Draw(PlayerSet::Controller, 1),
                Instruction::May { skip: 1 },
                Instruction::DiscardOneReflexiveNonlandManaValue(0),
            ],
        ),
        loyalty(
            -6,
            &[Instruction::CreateEmblem(Card::from_catalogue_id(10090))],
        ),
    ],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: one(object(1 | 64)),
        program: &[Instruction::DamageScaled(
            AmountValue::DiscardedCardManaValue,
        )],
    }],
    ..CardRules::EMPTY
};
