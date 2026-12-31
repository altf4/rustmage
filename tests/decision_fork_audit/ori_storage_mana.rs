use super::*;

const STORAGE: CardRules = CardRules {
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::ZERO,
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::Storage,
                3,
            )],
        ),
        ActivatedAbility::tap(&[
            Instruction::SourceCounterCost {
                kind: CounterKind::Storage,
            },
            Instruction::add_mana(
                ManaUnit::Colorless,
                AmountValue::PaidSourceCounterQuantity(CounterKind::Storage),
            ),
        ]),
    ],
    ..CardRules::EMPTY
};

pub(super) fn exercise(audit: &mut Audit) {
    let mut trial = Deal::new(&["Rogue's Passage", "Matter Reshaper"])
        .rules("Rogue's Passage", &STORAGE)
        .start(audit);
    trial.land("Rogue's Passage");
    let land = trial.id("Rogue's Passage");
    trial.activate("Rogue's Passage", 0);
    trial.pass();
    assert_eq!(trial.game().counter_count(land, CounterKind::Storage), 3);

    trial.announce("Matter Reshaper");
    trial.act(Action::AnnounceMana {
        card: land,
        ability: 1,
        counter_payment: Counters::default(),
        production: [0; 6],
    });
    assert_eq!(trial.kind(), K::SourceCounterAmount);
    assert_eq!(trial.game().source_counter_choice().unwrap().maximum, 3);
    trial.reject(Action::ChooseSourceCounterAmount { amount: 4 });
    trial.act(Action::ChooseSourceCounterAmount { amount: 2 });
    if !trial.game().object_view(land).tapped {
        trial.pay();
    }
    assert_eq!(trial.game().counter_count(land, CounterKind::Storage), 1);
    assert_eq!(trial.kind(), K::PayCosts);
    trial.pay();
}
