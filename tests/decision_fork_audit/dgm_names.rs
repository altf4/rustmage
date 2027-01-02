use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    const SPELL: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::OPPONENT)),
            &[Instruction::RevealTargetHandExileNonlandsAndSearch(
                AmountValue::ChosenX,
            )],
        ),
        extras: &CardExtras {
            x_symbols: 1,
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    // A voluntary early finish still opens a private search when none of
    // the remaining cards match. FinishSearch is then the only continuation.
    {
        let mut t = Deal::new(&["Damnable Pact"])
            .rules("Damnable Pact", &SPELL)
            .other(&["Hill Giant", "Divination"])
            .start(audit);
        t.announce("Damnable Pact");
        t.act(Action::ChooseX { value: 2 });
        t.act(Action::ChooseTarget {
            target: Target::Player(P1),
        });
        t.finish_payment();
        t.pass();
        let object = t.game().object_ref(t.id("Hill Giant"));
        t.act(Action::SelectResolutionExile { object });
        t.act(Action::FinishEffectChoice);
        let view = t.game().observe(P0).effect_choice.unwrap();
        assert!(view.candidates.is_empty());
        assert!(
            view.inspected_cards
                .unwrap()
                .iter()
                .any(|row| row.zone == Zone::Library)
        );
        assert!(t.game().observe(P1).effect_choice.is_none());
        assert_eq!(
            t.game().legal_actions(),
            [Action::Concede, Action::FinishSearch]
        );
        t.act(Action::FinishSearch);
        assert_eq!(t.kind(), K::Priority);
    }
    let mut t = Deal::new(&["Damnable Pact"])
        .rules("Damnable Pact", &SPELL)
        .other(&["Shock", "Divination", "Forest", "Shock"])
        .other_top(&["Divination", "Shock", "Swamp"])
        .start(audit);
    t.announce("Damnable Pact");
    t.act(Action::ChooseX { value: 2 });
    t.act(Action::ChooseTarget {
        target: Target::Player(P1),
    });
    t.finish_payment();
    t.pass();
    let select = |object| Action::SelectResolutionExile { object };
    assert_eq!(t.kind(), K::EffectChoice);
    let hand = t.game().observe(P0).effect_choice.unwrap();
    assert_eq!(
        hand.kind,
        EffectChoiceKind::ExileRevealedNonlands { owner: P1 }
    );
    assert!(hand.inspected_cards.is_none());
    assert!(t.game().observe(P1).effect_choice.is_none());
    let first = t.game().object_ref(t.id("Shock"));
    let second = t.game().object_ref(t.id("Divination"));
    let land = t
        .game()
        .observe(P0)
        .objects
        .into_iter()
        .find(|o| o.owner == P1 && o.zone == Zone::Hand && o.card == Card::Forest)
        .unwrap()
        .reference;
    assert!(t.game().observe(P0).known_hand.contains(&land));
    t.reject(select(land));
    t.reject(Action::FinishSearch);
    t.act(select(first));
    t.reject(select(first));
    assert_eq!(t.game().object_view(first.card).zone, Zone::Hand);
    t.act(select(second));
    for object in [first, second] {
        assert_eq!(t.game().object_view(object.card).zone, Zone::Exile);
    }
    t.reject(select(first));
    t.reject(Action::FinishEffectChoice);
    assert_eq!(t.kind(), K::EffectChoice);
    let view = t.game().observe(P0).effect_choice.unwrap();
    assert!(t.game().observe(P1).effect_choice.is_none());
    let inspected = view.inspected_cards.unwrap();
    let find = |card, zone| {
        inspected
            .iter()
            .find(|o| o.card == card && o.zone == zone)
            .unwrap()
            .reference
    };
    let library = find(Card::Shock, Zone::Library);
    let held = find(Card::Shock, Zone::Hand);
    let next = find(Card::Divination, Zone::Library);
    t.reject(select(next));
    t.act(select(library));
    t.reject(select(library));
    t.reject(Action::Pass);
    assert_eq!(t.game().object_view(library.card).zone, Zone::Library);
    assert!(t.game().observe(P1).effect_choice.is_none());
    t.act(Action::FinishSearch);
    assert_eq!(t.kind(), K::EffectChoice);
    assert_eq!(t.game().object_view(library.card).zone, Zone::Exile);
    assert_eq!(t.game().object_ref(held.card), held);
    t.reject(select(held));
    t.act(select(next));
    t.act(Action::FinishSearch);
    assert_eq!(t.kind(), K::Priority);
    assert_eq!(t.game().object_view(next.card).zone, Zone::Exile);
    assert_eq!(t.game().object_ref(held.card), held);
    assert!(t.game().observe(P0).effect_choice.is_none());
}
