"use client";

import { useEffect, useState } from "react";

const LIVE_AGENT_URL =
  "https://staging.aomi.chat/?agent=ryjen1%2Fkairo-agent&lock_agent=1";

const OUTCOMES = {
  approve: "Would approve",
  ask: "Would ask for approval",
  block: "Would block",
};

interface Scenario {
  id: "A" | "B" | "C";
  title: string;
  proposal: string;
  check: string;
  outcome: keyof typeof OUTCOMES;
  reason: string;
}

// Illustrative examples, not traces from the legacy runner or Aomi SDK.
const SCENARIOS: Scenario[] = [
  {
    id: "A",
    title: "Within policy",
    proposal: "Rebalance $200 from WETH/USDC to USDC/USDbC.",
    check: "$200 is below the $250 cap. The projected APR increase is 5.2 percentage points (above the 4-point minimum), and both pools are allowed.",
    outcome: "approve",
    reason: "This sample meets the spend, projected return, and pool rules.",
  },
  {
    id: "B",
    title: "Over the action cap",
    proposal: "Rebalance $1,500 from WETH/USDC to USDC/USDbC.",
    check: "$1,500 is above the $250 cap for automatic approval.",
    outcome: "ask",
    reason: "A person would need to approve the proposal before it could proceed.",
  },
  {
    id: "C",
    title: "Pool not on the list",
    proposal: "Add $150 of liquidity to an unlisted pool.",
    check: "The destination is not on the sample policy’s allowed pool list.",
    outcome: "block",
    reason: "The sample policy blocks proposals for unlisted pools, even below the spend cap.",
  },
];

function Replay({ scenario }: { scenario: Scenario }) {
  const [step, setStep] = useState(0);

  useEffect(() => {
    const checkTimer = window.setTimeout(() => setStep(1), 450);
    const outcomeTimer = window.setTimeout(() => setStep(2), 900);

    return () => {
      window.clearTimeout(checkTimer);
      window.clearTimeout(outcomeTimer);
    };
  }, []);

  return (
    <>
      <ol className="steps" aria-label="Sample policy trace">
        <li>
          <span>01 · Proposal</span>
          <p>{scenario.proposal}</p>
        </li>
        {step >= 1 && (
          <li>
            <span>02 · Policy check</span>
            <p>{scenario.check}</p>
          </li>
        )}
      </ol>
      <div className="result" role="status">
        {step >= 2 ? (
          <>
            <p className="eyebrow">Sample outcome</p>
            <p className="outcome" data-tone={scenario.outcome}>
              {OUTCOMES[scenario.outcome]}
            </p>
            <p>{scenario.reason}</p>
          </>
        ) : (
          <p>Replaying sample {scenario.id}…</p>
        )}
      </div>
    </>
  );
}

export default function DemoPage() {
  const [run, setRun] = useState<{ scenario: Scenario; sequence: number } | null>(
    null,
  );

  return (
    <>
      <header className="site-header">
        <div className="shell header-content">
          <span className="wordmark">
            <img src="/icon.svg" alt="" width={24} height={24} />
            kairo
          </span>
          <span className="mode">Sample replay</span>
        </div>
      </header>
      <main className="shell">
        <section className="intro" aria-labelledby="headline">
          <p className="eyebrow">Aerodrome policy demo</p>
          <h1 id="headline">What would kairo decide?</h1>
          <p className="lede">
            Replay three sample proposals to see when a policy would approve an
            action, ask you first, or block it.
          </p>
          <p className="disclosure">
            Sample data only. The replay runs in your browser without sign-in,
            a wallet, or live tool calls.
          </p>
        </section>

        <section aria-labelledby="scenarios-heading">
          <h2 id="scenarios-heading" className="section-heading">
            Choose a sample
          </h2>
          <div className="scenarios">
            {SCENARIOS.map((scenario) => (
              <button
                key={scenario.id}
                type="button"
                className="scenario"
                aria-pressed={run?.scenario.id === scenario.id}
                aria-controls="replay"
                onClick={() =>
                  setRun((previous) => ({
                    scenario,
                    sequence: (previous?.sequence ?? 0) + 1,
                  }))
                }
              >
                <span className="eyebrow">Scenario {scenario.id}</span>
                <strong>{scenario.title}</strong>
                <span className="proposal">{scenario.proposal}</span>
              </button>
            ))}
          </div>
        </section>

        <section id="replay" className="replay" aria-labelledby="replay-heading">
          <div className="replay-header">
            <h2 id="replay-heading" className="section-heading">
              Sample replay
            </h2>
            <span className="eyebrow">
              {run ? `Scenario ${run.scenario.id}` : "Ready"}
            </span>
          </div>
          {run ? (
            <Replay key={run.sequence} scenario={run.scenario} />
          ) : (
            <p className="empty">Select a scenario to see its sample decision.</p>
          )}
        </section>

        <section className="live-agent" aria-labelledby="live-agent-heading">
          <div>
            <p className="eyebrow">Optional · Read-only</p>
            <h2 id="live-agent-heading" className="section-heading">
              Chat with kairo
            </h2>
            <p className="live-agent-copy">
              Check Aerodrome positions on Base for a public address or ask for
              an unsaved draft. No policy checks or transactions.
            </p>
          </div>
          <div>
            <a
              className="live-agent-link"
              href={LIVE_AGENT_URL}
              target="_blank"
              rel="noopener noreferrer"
              aria-describedby="live-agent-destination"
            >
              Try the live agent <span aria-hidden="true">↗</span>
            </a>
            <p id="live-agent-destination" className="live-agent-destination">
              Opens Aomi staging in a new tab.
            </p>
          </div>
        </section>
      </main>
    </>
  );
}
