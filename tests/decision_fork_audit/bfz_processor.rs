use super::*;

const HIDDEN: CardRules = spell(&[Instruction::ExileLibrariesFaceDown(PlayerSet::Opponent)]);
const PUBLIC: CardRules = spell(&[Instruction::ExileTopLibrary {
    players: PlayerSet::Opponent,
    amount: AmountValue::Fixed(2),
    result: LibraryExile::Only,
}]);
const PROCESS_TWO: CardRules = spell(&[
    Instruction::MayProcessExiled { amount: 2, skip: 1 },
    Instruction::gain_life(5),
]);
const PAID_SPELL: CardRules = CardRules {
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost::PROCESS_EXILED),
        ..CardExtras::EMPTY
    },
    ..spell(&[Instruction::gain_life(3)])
};
const PAID_ACTIVATION: CardRules = CardRules {
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::PROCESS_EXILED),
            ..ActivationCost::mana(ManaCost::BLACK)
        },
        &[Instruction::gain_life(2)],
    )],
    ..opener(2, 2)
};
const ENTRY: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    extras: &CardExtras {
        entry_processor: Some(EntryProcessorSpec {
            amount: 2,
            kind: CounterKind::PlusOne,
            counters: 4,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

pub(super) fn exercise(audit: &mut Audit) {
    blind_pile(audit, false);
    blind_pile(audit, true);
    announced_costs(audit);
    entry_cost(audit);
}

fn blind_pile(audit: &mut Audit, reexile: bool) {
    let mut t = Deal::new(&["Opt", "Divination", "Rest in Peace"])
        .other_top(&["Plains", "Swamp", "Mountain", "Forest", "Island"])
        .rules("Opt", &HIDDEN)
        .rules("Divination", &PROCESS_TWO)
        .start(audit);
    if reexile {
        t.resolve("Rest in Peace");
        t.pass();
    }
    let hidden = t.game().state.players[P1.index()].library.clone();
    t.resolve("Opt");
    let old_exiles: Vec<_> = hidden
        .iter()
        .map(|&card| t.game().object_ref(card))
        .collect();
    t.resolve("Divination");
    assert_eq!(t.kind(), K::ProcessExile);
    let choose = t.game().observe(P0).processor_choice.unwrap();
    assert!(choose.optional);
    assert!(choose.cards.is_empty());
    assert_eq!(choose.remaining, 2);
    assert_eq!(choose.piles.len(), 1);
    let pile = choose.piles[0];
    assert_eq!(pile.remaining, 5);
    assert!(t.game().observe(P1).processor_choice.is_none());
    for card in hidden {
        t.reject(Action::ProcessExiledCard {
            object: t.game().object_ref(card),
        });
    }
    let rng = t.game().state.rng;
    let pick = Action::ProcessExiledPile { pile: pile.pile };
    t.act(pick.clone());
    assert_eq!(t.game().state.rng, rng);
    assert!(
        t.game()
            .observe(P0)
            .objects
            .iter()
            .all(|o| o.zone != Zone::Graveyard || o.owner == P0)
    );
    let second = t.game().observe(P0).processor_choice.unwrap();
    assert_eq!(second.remaining, 1);
    assert_eq!(second.piles[0].remaining, 4);
    t.act(pick);
    for viewer in [P0, P1] {
        let final_view = t.game().observe(viewer);
        assert_eq!(final_view.players[P0.index()].life, 25);
        let visible = final_view
            .objects
            .iter()
            .filter(|o| old_exiles.iter().any(|old| old.card == o.id))
            .collect::<Vec<_>>();
        assert_eq!(visible.len(), 2);
        let destination = if reexile {
            Zone::Exile
        } else {
            Zone::Graveyard
        };
        for object in visible {
            assert_eq!(object.zone, destination);
            assert!(!old_exiles.contains(&object.reference));
            assert!(!t.game().exiled_face_down(object.reference));
        }
    }
}

fn finish_mana_cost(t: &mut Trial<'_>) {
    t.pay();
    t.first(K::CastCosts);
    assert_eq!(t.kind(), K::ProcessExile);
    assert!(!t.game().observe(P0).processor_choice.unwrap().optional);
}

fn announced_costs(audit: &mut Audit) {
    let mut t = Deal::new(&["Opt", "Lightning Strike", "Grizzly Bears", "Rest in Peace"])
        .other_top(&["Swamp", "Mountain"])
        .rules("Opt", &PUBLIC)
        .rules("Lightning Strike", &PAID_SPELL)
        .rules("Grizzly Bears", &PAID_ACTIVATION)
        .start(audit);
    t.reject(Action::AnnounceCast {
        card: t.id("Lightning Strike"),
    });
    let activation = t.id("Grizzly Bears");
    assert_eq!(t.game().object_view(activation).zone, Zone::Battlefield);
    t.reject(Action::AnnounceActivate {
        card: activation,
        ability: 0,
        counter_payment: Counters::default(),
    });
    t.resolve("Opt");
    t.resolve("Rest in Peace");
    t.announce("Lightning Strike");
    finish_mana_cost(&mut t);
    t.reject(Action::DeclineProcessing);
    let choice = t.game().observe(P0).processor_choice.unwrap();
    assert!(choice.piles.is_empty());
    assert_eq!(choice.cards.len(), 2);
    let card = choice.cards[0];
    t.act(Action::ProcessExiledCard { object: card });
    let reexiled = t.game().object_ref(card.card);
    assert_ne!(reexiled, card);
    assert_eq!(t.game().object_view(card.card).zone, Zone::Exile);
    t.pass();
    assert_eq!(t.game().observe(P0).players[P0.index()].life, 23);
    t.announce_ability("Grizzly Bears", 0);
    finish_mana_cost(&mut t);
    t.reject(Action::ProcessExiledCard { object: card });
    t.act(Action::ProcessExiledCard { object: reexiled });
    t.pass();
    assert_eq!(t.game().observe(P0).players[P0.index()].life, 25);
}

fn entry_cost(audit: &mut Audit) {
    let mut t = Deal::new(&["Opt", "Grizzly Bears"])
        .other_top(&["Plains", "Swamp"])
        .rules("Opt", &PUBLIC)
        .rules("Grizzly Bears", &ENTRY)
        .start(audit);
    t.resolve("Opt");
    t.resolve("Grizzly Bears");
    assert_eq!(t.kind(), K::ProcessExile);
    let entrant = t.id("Grizzly Bears");
    assert_eq!(t.game().object_view(entrant).zone, Zone::Stack);
    let choices = t.game().observe(P0).processor_choice.unwrap();
    t.act(Action::ProcessExiledCard {
        object: choices.cards[0],
    });
    t.reject(Action::ProcessExiledCard {
        object: choices.cards[0],
    });
    assert_eq!(t.game().object_view(entrant).zone, Zone::Stack);
    t.act(Action::ProcessExiledCard {
        object: choices.cards[1],
    });
    assert_eq!(t.game().object_view(entrant).zone, Zone::Battlefield);
    assert_eq!(t.game().counter_count(entrant, CounterKind::PlusOne), 4);
}
