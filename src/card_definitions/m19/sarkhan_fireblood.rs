// Direct typed behavior from the paired Oracle and pinned XMage sources.

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(1, TargetPlan::NONE, &Instruction::may_discard_to_draw(1, 1)),
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::Combination {
                    mask: colors::ALL,
                    amount: 2,
                },
                quality: &ManaQuality::restricted(ManaRestriction::SpellSubtypeAny(&["Dragon"])),
            })],
        ),
        ActivatedAbility::loyalty(
            -7,
            TargetPlan::NONE,
            &[Instruction::create_tokens(Card::from_catalogue_id(5288), 4)],
        ),
    ],
    ..CardRules::EMPTY
};
