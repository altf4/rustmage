// Direct typed rules from pinned Oracle and XMage sources; gated pending integration.
const OWN_CREATURES: CountFilter = CountFilter::controlled(CREATURE_KIND);
const fn loyalty(change: i32, program: &'static [Instruction]) -> ActivatedAbility {
    ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost::loyalty(change),
        targets: TargetPlan::NONE,
        program,
        sorcery: true,
        once_per_turn: false,
    }
}
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LoyaltyAbilityActivated,
        &[Instruction::create_tokens(Card(5298), 1)],
    )],
    activated: &[
        loyalty(
            1,
            &[Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::Modify {
                    power: 1,
                    toughness: 0,
                    amount: AmountValue::Fixed(1),
                    keywords: Keywords::HASTE,
                },
            )],
        ),
        loyalty(
            -2,
            &[
                Instruction::discard_hand(PlayerSet::Controller),
                Instruction::Draw(
                    PlayerSet::Controller,
                    AmountValue::Stat(StatValue::Count(OWN_CREATURES)),
                ),
            ],
        ),
        loyalty(-3, &[Instruction::DamageCreaturesExceptControlledTokens(4)]),
    ],
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
