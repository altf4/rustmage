//! Origin permissions, independent casting alternatives and their exact payments.
use crate::support::*;
use rustmage::PaidCastOrigin;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const ONE: ManaCost = ManaCost {
    colored: [0; 6],
    generic: 1,
};
const QUALIFIED: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SubtypeSpellAlternativeManaCost {
            subtype: "Curse",
            cost: ONE,
        }],
    }],
    ..CardRules::EMPTY
};
const PAID_OFFER: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::ExileTopMayCastPaid]),
    ..CardRules::EMPTY
};
const CREATURE_FILTER: SacrificeFilter = SacrificeFilter {
    keywords: Keywords::NONE,
    source_only: false,
    kinds: 1,
    nonland: false,
    other: false,
    tokens: None,
    artifact_enchantment_or_token: false,
    subtype: None,
};
const CURSE_WITH_COST: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Player {
        opponent_only: false,
    }))),
    extras: &CardExtras {
        enchant_player: true,
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::Sacrifice,
            filter: CREATURE_FILTER,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn alternative(
    g: &Game,
    source: CardId,
    spell: CardId,
    face: CastFace,
    origin: PaidCastOrigin,
) -> Action {
    Action::AnnounceCastWithManaAlternative {
        provider: g.object_ref(source),
        object: g.object_ref(spell),
        face,
        origin,
        cost: ONE,
        flash_surcharge: false,
    }
}

fn replay(g: &mut Game, action: Action) {
    let position = g.legal_actions().iter().position(|a| *a == action).unwrap();
    let old = g.snapshot();
    let mut indexed = g.clone();
    indexed
        .apply_index(g.actor().unwrap(), g.revision(), position)
        .unwrap();
    act(g, action);
    assert_eq!(g.snapshot(), indexed.snapshot());
    indexed.restore(&old).unwrap();
    assert_eq!(indexed.snapshot(), old);
}

fn pay_with_card(g: &mut Game, id: CardId) {
    for _ in 0..12 {
        match g.state.pending {
            Pending::Priority | Pending::ResolutionCasts { .. } => return,
            Pending::CastCosts { .. } => choose(g, |a| matches!(a, Action::ChooseCastCost { .. })),
            Pending::AdditionalCost { .. } => {
                let object = g.object_ref(id);
                act(g, Action::ChooseAdditionalCost { object });
            }
            _ => pay(g),
        }
    }
    panic!("cast cost resolution did not finish");
}

#[test]
fn the_selected_aura_subtype_replaces_one_mana_base_but_keeps_the_tax_and_required_sacrifice() {
    let provider = Card::from_name("Anthem of Champions").unwrap();
    let curse = Card::from_name("Curse of Shaken Faith").unwrap();
    let scope = fixture_rules::activate(&[(provider, &QUALIFIED), (curse, &CURSE_WITH_COST)]);
    scope.pair_faces(Card::HillGiant, curse);
    let p = Player::P1;
    let q = p.other();
    let mut g = scenario(p);
    let a = spawn(&mut g, p, provider, Zone::Battlefield);
    let b = spawn(&mut g, p, provider, Zone::Battlefield);
    let theirs = spawn(&mut g, q, provider, Zone::Battlefield);
    put(&mut g, q, "Thalia, Guardian of Thraben", Zone::Battlefield);
    let spell = spawn(&mut g, p, Card::HillGiant, Zone::Hand);
    let other_aura = put(&mut g, p, "Pacifism", Zone::Hand);
    let action = alternative(&g, a, spell, CastFace::Back, PaidCastOrigin::Ordinary);
    g.state.players[p.index()].mana = [0, 2, 0, 0, 0, 0];
    reject(&mut g, action.clone());
    let sacrifice = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 0];
    reject(&mut g, action.clone());
    g.state.players[p.index()].mana = [0, 2, 0, 0, 0, 0];
    for invalid in [
        alternative(&g, a, spell, CastFace::Normal, PaidCastOrigin::Ordinary),
        alternative(&g, theirs, spell, CastFace::Back, PaidCastOrigin::Ordinary),
        alternative(
            &g,
            b,
            other_aura,
            CastFace::Normal,
            PaidCastOrigin::Ordinary,
        ),
    ] {
        reject(&mut g, invalid);
    }
    assert!(g.legal_actions().contains(&alternative(
        &g,
        b,
        spell,
        CastFace::Back,
        PaidCastOrigin::Ordinary
    )));
    replay(&mut g, action);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(q),
        },
    );
    pay_with_card(&mut g, sacrifice);
    let receipt = g.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(receipt.face, CastFace::Back);
    assert_eq!(receipt.payment, [0, 2, 0, 0, 0, 0]);
    assert_eq!(g.object_view(sacrifice).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(spell).card, curse);
    assert_eq!(g.state.objects[spell as usize].attached_to_player, Some(q));
}

#[test]
fn the_subtype_alternative_requires_an_independent_origin_and_works_in_a_paid_resolution_offer() {
    let provider = Card::from_name("Anthem of Champions").unwrap();
    let _rules =
        fixture_rules::activate(&[(provider, &QUALIFIED), (Card::Divination, &PAID_OFFER)]);
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(p);
    let source = spawn(&mut g, p, provider, Zone::Battlefield);
    let spell = put(&mut g, p, "Curse of Shaken Faith", Zone::Library);
    let ordinary = alternative(
        &g,
        source,
        spell,
        CastFace::Normal,
        PaidCastOrigin::Ordinary,
    );
    reject(&mut g, ordinary);
    let offer = put(&mut g, p, "Divination", Zone::Hand);
    cast(&mut g, offer, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert!(matches!(g.state.pending, Pending::ResolutionCasts { .. }));
    g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 0];
    let action = alternative(
        &g,
        source,
        spell,
        CastFace::Normal,
        PaidCastOrigin::PaidResolution,
    );
    let mut decline = g.clone();
    act(&mut decline, Action::FinishResolutionCasts);
    settle(&mut decline);
    let expired = alternative(
        &decline,
        source,
        spell,
        CastFace::Normal,
        PaidCastOrigin::Ordinary,
    );
    reject(&mut decline, expired);
    replay(&mut g, action);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(q),
        },
    );
    pay(&mut g);
    assert_eq!(
        g.state.stack.last().unwrap().cast.unwrap().payment,
        [0, 1, 0, 0, 0, 0]
    );
    if matches!(g.state.pending, Pending::ResolutionCasts { .. }) {
        act(&mut g, Action::FinishResolutionCasts);
    }
    settle(&mut g);
    assert_eq!(g.state.objects[spell as usize].attached_to_player, Some(q));
}
