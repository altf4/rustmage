// Direct typed behavior from the paired Oracle and pinned XMage sources.
const fn loyalty(
    change: i32,
    targets: TargetPlan,
    program: &'static [Instruction],
) -> ActivatedAbility {
    ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            loyalty: Some(change),
            ..ActivationCost::ZERO
        },
        targets,
        program,
        cycling: false,
        exhaust: false,
        sorcery: true,
        once_per_turn: false,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    activated: &[
        loyalty(1, TargetPlan::NONE, &[Instruction::discard_up_to_draw(1)]),
        loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::Combination {
                    mask: 31,
                    amount: 2,
                },
                quality: &ManaQuality {
                    restriction: ManaRestriction::SpellSubtypeAny(&["Dragon"]),
                    spell_bonus: ManaSpellBonus::None,
                    retention: ManaRetention::Step,
                },
            })],
        ),
        loyalty(
            -7,
            TargetPlan::NONE,
            &[Instruction::create_tokens(Card::from_catalogue_id(5288), 4)],
        ),
    ],
    ..CardRules::EMPTY
};
