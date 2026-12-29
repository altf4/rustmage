// Direct typed rules from the pinned Oracle and XMage sources.
const DAMAGE: TriggerCondition = TriggerCondition::COMBAT_DAMAGE_TO_PLAYER;
const LOOK: &[Instruction] = &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
    LibraryLook::Amount(AmountValue::DamageEventAmount),
    LibrarySelectionSpec {
        count: LibrarySelectionCount::Fixed(1),
        filter: LibrarySelectionFilter::Any,
        optional: false,
        reveal: false,
        remainder: LibraryRemainder::Graveyard,
    },
))];
const BLUE: ManaCost = ManaCost::with_symbols(2, &[ChoiceColor::Blue]);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[
        TriggeredAbility::untargeted(DAMAGE, LOOK),
        TriggeredAbility::untargeted(TriggerCondition::Granted(&DAMAGE), LOOK),
    ],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                alternatives: &[BLUE],
                exile_self: true,
                ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Black]))
            },
            one(TargetRule::YOUR_CREATURE),
            &[
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
                Instruction::GrantTargetPermanentTrigger(1),
            ],
        )
    }],
    extras: &CardExtras {
        cost_alternatives: &[BLUE],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
