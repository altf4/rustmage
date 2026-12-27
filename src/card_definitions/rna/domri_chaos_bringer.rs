const RIOT_MANA: ManaProduction = ManaProduction::Tagged {
    production: &ManaProduction::Choice {
        mask: (1 << 3) | (1 << 4),
        amount: 1,
    },
    quality: &ManaQuality {
        restriction: ManaRestriction::Unrestricted,
        spell_bonus: ManaSpellBonus::CreatureSpellRiot,
        retention: ManaRetention::Step,
    },
};

const fn loyalty(
    amount: i32,
    targets: TargetPlan,
    program: &'static [Instruction],
) -> ActivatedAbility {
    ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            loyalty: Some(amount),
            ..ActivationCost::ZERO
        },
        targets,
        program,
        sorcery: true,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        loyalty(1, TargetPlan::NONE, &[Instruction::AddMana(RIOT_MANA)]),
        loyalty(
            -3,
            TargetPlan::NONE,
            &[Instruction::SelectLibraryTo(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    look: 4,
                    count: LibrarySelectionCount::Fixed(2),
                    filter: LibrarySelectionFilter::Kinds(1),
                    optional: true,
                    reveal: true,
                    remainder: LibraryRemainder::BottomRandom,
                },
                look: LibraryLook::Fixed(4),
                destination: LibraryPickDestination::Hand,
                public: false,
                maximum_mana_value: None,
            })],
        ),
        loyalty(
            -8,
            TargetPlan::NONE,
            &[Instruction::CreateEmblem(Card::from_catalogue_id(11426))],
        ),
    ],
    ..CardRules::EMPTY
};
